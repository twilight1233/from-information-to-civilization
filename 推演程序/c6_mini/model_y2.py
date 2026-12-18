"""C6-mini CASE-Y: Chinese brand/national-identity opinion event (signed narrative).
Independent Python prototype; not the main Rust model.
Public de-sensitized: CASE-Y / event day e=0..24 / company A (listed) / brand B (unlisted) / E1..E25.
Real mapping is private.
"""
from __future__ import annotations
import csv, math
from dataclasses import dataclass, field
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
DATA = HERE / "data"
N_DAYS = 25
STAGE1_END = 12      # e=0..12 (13 trading days)
STAGE2_START = 13    # e=13..24 (12 trading days)

# e: (label, salience 0..1, signed news -1..1; negative = bad for A)
EVENTS = {
    0: ("E1_founder_B_passed", 0.50, -0.35), 1: ("E2_mourning_old_rivalry", 0.50, -0.35),
    2: ("E3_old_rivalry_resurfaces", 0.60, -0.45), 3: ("E4_online_discussion", 0.60, -0.45),
    4: ("E5_accusations_spread", 0.70, -0.55), 5: ("E6_A_statement_backlash", 1.00, -0.80),
    6: ("E7_backlash_peak", 1.00, -0.85), 7: ("E8_company_says_normal", 0.80, -0.55),
    8: ("E9_packaging_controversy", 0.90, -0.75), 9: ("E10_boycott_spreads", 1.00, -0.70),
    10: ("E11_media_discussion", 0.80, -0.45), 11: ("E12_online_peak", 1.00, -0.55),
    12: ("E13_peak_continues", 0.90, -0.55),
    13: ("E14_second_wave", 1.00, -0.90), 14: ("E15_second_wave", 1.00, -0.90),
    15: ("E16_aftermath", 0.70, -0.60), 16: ("E17_aftermath", 0.70, -0.50),
    17: ("E18_aftermath", 0.60, -0.50), 18: ("E19_aftermath", 0.70, -0.50),
    19: ("E20_second_dip", 0.90, -0.90), 20: ("E21_aftermath", 0.70, -0.50),
    21: ("E22_results_attention", 0.50, -0.20), 22: ("E23_results_attention", 1.00, 0.10),
    23: ("E24_recovery", 0.70, 0.40), 24: ("E25_recovery", 0.90, 0.70),
}


def default_params(**overrides):
    p = dict(
        n_agents=2000,
        # attention
        a_decay=0.35, a0=-1.5, a_news=3.0, a_social=1.5, a_ret=0.8, a_algo=1.0,
        # trust in company A
        t_decay=0.25, t0=0.3, t_news=1.5, t_social=2.0, t_ret=0.8, t_id=-0.5,
        d_gain=0.25, d_decay=0.12, d_trust=1.0,
        # B-camp / national identity
        i_decay=0.08, i0=-0.8, i_news=1.2, i_neg=1.2, i_social=1.5, i_att=0.8,
        # trading
        buy0=-3.6, buy_trust=2.5, buy_att=1.0, buy_news=2.0, buy_mom=2.0, buy_id=1.0, buy_mat=0.5,
        sell0=-4.0, sell_trust=1.5, sell_news=2.0, sell_loss=1.5, sell_id=1.0, sell_mat=1.5,
        # volume
        vol_floor=0.25, vol_k=18.0, vol_gamma=1.15, vol_sal=0.6,
        # price
        k_flow=1.0, k_mom=0.15, k_rev=0.05, sigma=0.018,
        # saturation / switches
        att_sat=0.4, mom_sat=0.2, narrative_on=1.0, algo=1.0,
    )
    p.update(overrides); return p


@dataclass
class CaseData:
    close_norm: np.ndarray
    volume_norm: np.ndarray
    meta: dict = field(default_factory=dict)
    @property
    def n_days(self): return len(self.close_norm)


def load_case_data():
    rows = list(csv.DictReader(open(DATA / "case_y_daily.csv", encoding="utf-8")))
    return CaseData(close_norm=np.array([float(r["close_norm"]) for r in rows]),
                    volume_norm=np.array([float(r["volume_norm"]) for r in rows]))


def event_arrays(n_days):
    news = np.zeros(n_days); sal = np.zeros(n_days)
    for e, (_, sv, nv) in EVENTS.items():
        if e < n_days:
            sal[e] = sv; news[e] = nv
    return news, sal


def sigmoid(x): return 1.0 / (1.0 + np.exp(-np.clip(x, -30.0, 30.0)))


def simulate(p, seed=0, event_mode="conditioned", n_days=None, n_agents=None, data=None):
    rng = np.random.default_rng(seed)
    if data is None: data = load_case_data()
    if n_days is None: n_days = data.n_days
    N = int(n_agents or p["n_agents"])
    news_all, sal_all = event_arrays(n_days)
    susc = np.clip(rng.beta(2, 3, size=N), 0.02, 0.98)
    attention = np.clip(rng.beta(1.5, 3, size=N) * 0.6, 0, 1)
    trust = np.clip(rng.beta(3, 2, size=N), 0.05, 0.95)
    identity = np.clip(rng.beta(2, 3, size=N) * 0.7, 0, 1)
    price = 1.0; fund = 1.0; prev_ret = 0.0; damage = 0.0
    out = dict(vol=np.zeros(n_days), price=np.zeros(n_days), ret=np.zeros(n_days),
               attention=np.zeros(n_days), trust=np.zeros(n_days), identity=np.zeros(n_days),
               buy=np.zeros(n_days), sell=np.zeros(n_days))
    for t in range(n_days):
        if event_mode != "blind" or t <= STAGE1_END:
            news_t = float(news_all[t]); sal_t = float(sal_all[t])
        else:
            news_t = 0.0; sal_t = 0.0
        abs_news = abs(news_t)
        A_prev = float(attention.mean()); T_prev = float(trust.mean()); I_prev = float(identity.mean())
        news_eff = sal_t * max(0.0, 1.0 - p.get("att_sat", 0.4) * A_prev)
        damage = (1 - p.get("d_decay", 0.12)) * damage + p.get("d_gain", 0.25) * max(0.0, -news_t) * sal_t
        trust_eff = trust - p.get("d_trust", 1.0) * damage
        # attention
        z = (p["a0"] + p["a_news"] * news_eff * susc + p["a_social"] * A_prev
             + p["a_ret"] * np.clip(prev_ret, -0.2, 0.8) + p["a_algo"] * p["algo"] * A_prev * news_eff
             + 0.35 * rng.normal(size=N))
        attention = (1 - p["a_decay"]) * attention + p["a_decay"] * sigmoid(z)
        # trust
        z = (p["t0"] + p["t_news"] * news_t * (0.5 + 0.5 * sal_t) + p["t_social"] * (T_prev - 0.5)
             + p["t_ret"] * np.clip(prev_ret, -0.2, 0.8) + p["t_id"] * (identity - 0.5)
             + 0.35 * rng.normal(size=N))
        trust = (1 - p["t_decay"]) * trust + p["t_decay"] * sigmoid(z)
        # B-camp/national identity
        z = (p["i0"] + p["i_news"] * news_eff + p["i_neg"] * max(0.0, -news_t)
             + p["i_social"] * (I_prev - 0.5) + p["i_att"] * (attention - 0.5)
             + 0.30 * rng.normal(size=N))
        identity = (1 - p["i_decay"]) * identity + p["i_decay"] * sigmoid(z)
        material = fund / price - 1.0
        narrative_on = p["narrative_on"]
        zb = (p["buy0"] + p["buy_trust"] * (trust_eff - 0.5) + p["buy_att"] * narrative_on * (attention - 0.5)
              + p["buy_news"] * news_t + p["buy_mom"] * narrative_on * np.clip(prev_ret, -0.2, 0.5)
              - p["buy_id"] * narrative_on * (identity - 0.5) + p["buy_mat"] * material
              + 0.25 * rng.normal(size=N))
        pbuy = sigmoid(zb)
        zs = (p["sell0"] + p["sell_trust"] * (0.5 - trust_eff) + p["sell_news"] * max(0.0, -news_t)
              + p["sell_loss"] * narrative_on * max(0.0, -prev_ret) + p["sell_id"] * narrative_on * (identity - 0.5)
              + p["sell_mat"] * (-material) + 0.25 * rng.normal(size=N))
        psell = sigmoid(zs)
        bf = float(pbuy.mean()); sf = float(psell.mean()); net = bf - sf
        ret = (p["k_flow"] * net + p["k_mom"] * np.clip(prev_ret, -0.3, 0.5)
               + p["k_rev"] * material + p["sigma"] * rng.normal())
        ret = float(np.clip(ret, -0.25, 0.25)); price = price * math.exp(ret)
        activity = bf + sf
        vol_mult = (p["vol_floor"] + p["vol_k"] * (activity ** p["vol_gamma"]) + p.get("vol_sal", 0.6) * sal_t) * math.exp(0.10 * rng.normal())
        out["vol"][t] = vol_mult; out["price"][t] = price; out["ret"][t] = ret
        out["attention"][t] = float(attention.mean()); out["trust"][t] = float(trust.mean()); out["identity"][t] = float(identity.mean())
        out["buy"][t] = bf; out["sell"][t] = sf; prev_ret = ret
    return out


def material_params(base):
    p = dict(base)
    p.update(narrative_on=0.0, algo=0.0, a_news=0.0, a_social=0.0, a_ret=0.0, a_algo=0.0,
             t_news=0.0, t_social=0.0, t_ret=0.0, t_id=0.0,
             i_news=0.0, i_neg=0.0, i_social=0.0, i_att=0.0, d_gain=0.0,
             buy_att=0.0, buy_news=0.0, buy_mom=0.0, buy_id=0.0, sell_news=0.0, sell_loss=0.0, sell_id=0.0)
    return p


def run_ensemble(p, data, n_worlds=256, seeds=None, event_mode="conditioned", n_agents=None):
    if seeds is None: seeds = list(range(n_worlds))
    outs = [simulate(p, seed=s, event_mode=event_mode, n_agents=n_agents, data=data) for s in seeds]
    keys = ["vol", "price", "ret", "attention", "trust", "identity", "buy", "sell"]
    return {k: np.stack([o[k] for o in outs]) for k in keys}, seeds


def metrics(pred, actual, eps=1e-9):
    pred = np.asarray(pred, dtype=float); actual = np.asarray(actual, dtype=float)
    lp = np.log10(np.maximum(pred, eps)); la = np.log10(np.maximum(actual, eps))
    return dict(rmse=float(np.sqrt(np.mean((lp - la) ** 2))), mae=float(np.mean(np.abs(lp - la))),
                corr=float(np.corrcoef(lp, la)[0, 1]) if np.std(lp) > 0 and np.std(la) > 0 else float("nan"),
                bias=float(np.mean(lp - la)))
