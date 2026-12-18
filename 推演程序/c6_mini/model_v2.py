"""C6-mini: narrative market sandbox (de-sensitized CASE-X).

Independent prototype for C6-opinion; does NOT touch the main civsim Rust model.
Case data: relative trading days t=0..45; normalized close/volume; see data/.
Real-world mapping is private; public labels are E1..E9.

Model summary (see PREREGISTRATION.md for pre-registered family):
  - N retail agents with attention / belief / camp identity / trading probabilities.
  - Narrative shocks + social contagion + platform algorithm + buy restrictions.
  - Structural short-covering + fundamental anchor + market impact.
  - Returns are a reduced-form market impact; price prediction is secondary.
"""
from __future__ import annotations

import csv
import math
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
DATA = HERE / "data"

# ---- event-only timeline (public, de-sensitized; event day e=0..18) ----
# CASE-X event duration = 19 trading days (real event window); pre-event data only for normalization.
# e=0..8 calibration/early; e=9..18 validation/late.
TRAIN_END = 8
VALIDATION_START = 9
N_DAYS = 19

EVENTS = {
    0: ("E1_board_or_turnaround", 0.35),
    2: ("E2_squeeze_narrative", 1.00),
    5: ("E3_short_seller_challenge", 0.65),
    8: ("E4_short_interest_surge", 1.20),
    9: ("E5_momentum_attention", 0.50),
    10: ("E6_celebrity_attention", 0.50),
    11: ("E7_peak_attention", 0.15),
    12: ("E8_platform_buy_restriction", 0.80),
    13: ("E9_limited_buy_restored", 0.55),
    14: ("E10_limit_relaxed", 0.35),
    15: ("E11_limit_raised", 0.55),
    17: ("E12_restrictions_lifted", 0.45),
    18: ("E13_full_trading", 0.55),
}
BUY_ALLOWED_OVERRIDE = {12: 0.0, 13: 0.6, 14: 0.6, 15: 0.8, 16: 0.8, 17: 1.0, 18: 1.0}


def default_params(**overrides):
    p = dict(
        n_agents=2000,
        # attention
        a_decay=0.35, a0=-1.5, a_news=5.0, a_social=1.5, a_ret=0.8, a_algo=2.0,
        # narrative belief
        b_decay=0.30, b0=-0.2, b_news=3.5, b_social=2.0, b_ret=0.8, b_id=0.8,
        # camp identity
        i_decay=0.08, i0=-0.2, i_news=1.5, i_restrict=2.0, i_social=1.5, i_att=0.8,
        # trading probabilities
        buy0=-3.0, buy_news=2.5, buy_att=1.0, buy_bel=2.0, buy_id=1.0,
        buy_mom=2.5, buy_mat=0.5,
        sell0=-4.3, sell_rest=1.0, sell_loss=1.0, sell_mat=2.0, sell_bel=0.8, sell_id=0.5,
        # volume mapping (nonlinear activity -> relative volume)
        vol_floor=0.30, vol_k=40.0, vol_gamma=1.15,
        # price / structural
        k_flow=1.20, k_mom=0.0, k_rev=0.08, k_short=0.25,
        cover0=0.02, cover_att=0.20, cover_ret=0.0, sigma=0.02,
        # v2 saturation/fatigue
        att_sat=0.45, mom_sat=0.35, news_eff_sat=0.0,
        # switches
        narrative_on=1.0, algo=1.0,
    )
    p.update(overrides)
    return p


@dataclass
class CaseData:
    close_norm: np.ndarray
    volume_norm: np.ndarray
    meta: dict = field(default_factory=dict)

    @property
    def n_days(self):
        return len(self.close_norm)


def load_case_data():
    rows = list(csv.DictReader(open(DATA / "case_x_event.csv", encoding="utf-8")))
    close = np.array([float(r["close_norm"]) for r in rows], dtype=float)
    vol = np.array([float(r["volume_norm"]) for r in rows], dtype=float)
    meta = {}
    return CaseData(close_norm=close, volume_norm=vol, meta=meta)


def event_arrays(n_days):
    news = np.zeros(n_days)
    buy = np.ones(n_days)
    for t, (_, v) in EVENTS.items():
        if t < n_days:
            news[t] = v
    for t, v in BUY_ALLOWED_OVERRIDE.items():
        if t < n_days:
            buy[t] = v
    return news, buy


def sigmoid(x):
    return 1.0 / (1.0 + np.exp(-np.clip(x, -30.0, 30.0)))


def simulate(p, seed=0, event_mode="conditioned", n_days=None, n_agents=None, data=None):
    """Run one world.

    event_mode:
      - "conditioned": use all pre-registered events/restrictions.
      - "blind": after TRAIN_END, set news=0 and buy_allowed=1 (no future events).
    """
    rng = np.random.default_rng(seed)
    if data is None:
        data = load_case_data()
    if n_days is None:
        n_days = data.n_days
    N = int(n_agents or p["n_agents"])
    news_all, buy_all = event_arrays(n_days)

    # heterogeneous traits
    susc = np.clip(rng.beta(2, 3, size=N), 0.02, 0.98)
    attention = np.clip(rng.beta(1.5, 3, size=N) * 0.6, 0, 1)
    belief = np.clip(rng.beta(2, 3, size=N), 0, 1)
    identity = np.clip(rng.beta(2, 3, size=N) * 0.9, 0, 1)

    price = 1.0
    fund = 1.0
    short = 1.0
    prev_ret = 0.0
    out = dict(
        vol=np.zeros(n_days), price=np.zeros(n_days), ret=np.zeros(n_days),
        attention=np.zeros(n_days), belief=np.zeros(n_days), identity=np.zeros(n_days),
        buy=np.zeros(n_days), sell=np.zeros(n_days), short=np.zeros(n_days),
    )

    for t in range(n_days):
        if event_mode == "blind" and t > TRAIN_END:
            news_t, buy_allowed_t = 0.0, 1.0
        else:
            news_t, buy_allowed_t = float(news_all[t]), float(buy_all[t])
        restriction = 1.0 - buy_allowed_t
        A_prev = float(attention.mean())
        B_prev = float(belief.mean())
        I_prev = float(identity.mean())
        news_eff = news_t * max(0.0, 1.0 - p.get("att_sat", 0.45) * A_prev) * max(0.0, 1.0 - p.get("news_eff_sat", 0.0) * news_t)

        # --- attention ---
        z = (
            p["a0"]
            + p["a_news"] * news_eff * susc
            + p["a_social"] * A_prev
            + p["a_ret"] * np.clip(prev_ret, -0.2, 0.8)
            + p["a_algo"] * p["algo"] * A_prev * news_eff
            + 0.40 * rng.normal(size=N)
        )
        attention = (1 - p["a_decay"]) * attention + p["a_decay"] * sigmoid(z)

        # --- narrative belief ---
        z = (
            p["b0"]
            + p["b_news"] * news_eff
            + p["b_social"] * (B_prev - 0.5)
            + p["b_ret"] * np.clip(prev_ret, -0.2, 0.8)
            + p["b_id"] * (identity - 0.5)
            + 0.50 * rng.normal(size=N)
        )
        belief = (1 - p["b_decay"]) * belief + p["b_decay"] * sigmoid(z)

        # --- camp identity ---
        z = (
            p["i0"]
            + p["i_news"] * news_eff
            + p["i_restrict"] * restriction
            + p["i_social"] * (I_prev - 0.5)
            + p["i_att"] * (attention - 0.5)
            + 0.35 * rng.normal(size=N)
        )
        identity = (1 - p["i_decay"]) * identity + p["i_decay"] * sigmoid(z)

        # --- trading probabilities ---
        material = fund / price - 1.0
        narrative_on = p["narrative_on"]
        zb = (
            p["buy0"]
            + p["buy_news"] * news_eff
            + p["buy_att"] * narrative_on * (attention - 0.5)
            + p["buy_bel"] * narrative_on * (belief - 0.5)
            + p["buy_id"] * narrative_on * (identity - 0.5)
            + p["buy_mom"] * narrative_on * np.clip(prev_ret, -0.3, 0.9) * max(0.0, 1.0 - p.get("mom_sat", 0.35) * A_prev)
            + p["buy_mat"] * material
            + 0.25 * rng.normal(size=N)
        )
        pbuy = sigmoid(zb) * buy_allowed_t

        zs = (
            p["sell0"]
            + p["sell_rest"] * restriction
            + p["sell_loss"] * narrative_on * max(0.0, -prev_ret)
            + p["sell_mat"] * (-material)
            + p["sell_bel"] * narrative_on * (0.5 - belief)
            - p["sell_id"] * narrative_on * (identity - 0.5)
            + 0.25 * rng.normal(size=N)
        )
        psell = sigmoid(zs)

        bf = float(pbuy.mean())
        sf = float(psell.mean())
        net = bf - sf

        # structural short covering (slow, attention-dependent; no explosive feedback)
        cover = p["cover0"] * short * (0.05 + p.get("cover_att", 0.20) * float(attention.mean()) + p.get("cover_ret", 0.0) * max(0.0, prev_ret))
        cover = float(np.clip(cover, 0.0, 0.5))
        short = max(0.0, short - cover * 0.9)

        ret = (
            p["k_flow"] * net
            + p["k_mom"] * np.clip(prev_ret, -0.5, 0.8)
            + p["k_rev"] * material
            + p["k_short"] * cover
            + p["sigma"] * rng.normal()
        )
        ret = float(np.clip(ret, -0.85, 1.0))
        price = price * math.exp(ret)

        activity = bf + sf
        vol_mult = (p["vol_floor"] + p["vol_k"] * (activity ** p["vol_gamma"])) * math.exp(0.12 * rng.normal())

        out["vol"][t] = vol_mult
        out["price"][t] = price
        out["ret"][t] = ret
        out["attention"][t] = float(attention.mean())
        out["belief"][t] = float(belief.mean())
        out["identity"][t] = float(identity.mean())
        out["buy"][t] = bf
        out["sell"][t] = sf
        out["short"][t] = short
        prev_ret = ret

    return out


def material_params(base):
    """Ablation: no narrative, identity, media algorithm, momentum, or news response."""
    p = dict(base)
    p.update(
        narrative_on=0.0, algo=0.0,
        a_news=0.0, a_social=0.0, a_ret=0.0, a_algo=0.0,
        b_news=0.0, b_social=0.0, b_ret=0.0, b_id=0.0,
        i_news=0.0, i_restrict=0.0, i_social=0.0, i_att=0.0,
        buy_news=0.0, buy_att=0.0, buy_bel=0.0, buy_id=0.0, buy_mom=0.0,
        sell_loss=0.0, sell_bel=0.0, sell_id=0.0,
    )
    return p


def run_ensemble(p, data, n_worlds=256, seeds=None, event_mode="conditioned", n_agents=None):
    if seeds is None:
        seeds = list(range(n_worlds))
    outs = [simulate(p, seed=s, event_mode=event_mode, n_agents=n_agents, data=data) for s in seeds]
    keys = ["vol", "price", "ret", "attention", "belief", "identity", "buy", "sell", "short"]
    return {k: np.stack([o[k] for o in outs]) for k in keys}, seeds


def metrics(pred, actual, eps=1e-9):
    """Log10-scale error and correlations for a series (pred vs actual)."""
    pred = np.asarray(pred, dtype=float)
    actual = np.asarray(actual, dtype=float)
    lp = np.log10(np.maximum(pred, eps))
    la = np.log10(np.maximum(actual, eps))
    return dict(
        rmse=float(np.sqrt(np.mean((lp - la) ** 2))),
        mae=float(np.mean(np.abs(lp - la))),
        corr=float(np.corrcoef(lp, la)[0, 1]) if np.std(lp) > 0 and np.std(la) > 0 else float("nan"),
        bias=float(np.mean(lp - la)),
    )
