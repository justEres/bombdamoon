#!/usr/bin/env python3
"""CSV aus cargo test market_research als überprüfbare Gesamtverläufe darstellen."""
from pathlib import Path
import csv
import json
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle

root = Path(__file__).resolve().parent.parent
folder = root / 'docs/analysis'
def read(label):
    samples = {}
    with (folder / f'market_{label}.csv').open() as f:
        for row in csv.DictReader(f):
            samples.setdefault(int(row['seed']), []).append((float(row['seconds']), float(row['price']), bool(int(row['night'])), bool(int(row['cloud']))))
    return samples
before, after = read('before'), read('after')
plt.rcParams.update({'font.size': 9, 'axes.spines.top': False, 'axes.spines.right': False, 'figure.dpi': 140})
fig, axes = plt.subplots(3, 2, figsize=(12, 8), sharex=True, sharey=True)
for seed, ax in zip(sorted(after), axes.flat):
    series = after[seed]
    ax.plot([r[0] / 60 for r in series], [r[1] for r in series], linewidth=.65, color='#8a5020')
    ax.axhline(1, color='#586572', linewidth=.8, linestyle='--')
    ax.axhline(.45, color='#c9a8a2', linewidth=.6)
    ax.axhline(1.65, color='#c9a8a2', linewidth=.6)
    ax.set(title=f'Seed {seed} · 2 Stunden', ylim=(.4,1.7), xlim=(0,120), ylabel='Geld je Energie')
    ax.grid(alpha=.15)
for ax in axes[-1]: ax.set_xlabel('Spielzeit in Minuten')
fig.suptitle('Strommarkt: sechs vollständige längere Sitzungen · neues Zufallsmodell', fontsize=13)
fig.tight_layout()
fig.savefig(folder/'market-sessions.png'); fig.savefig(folder/'market-sessions.svg'); plt.close(fig)

fig, axes = plt.subplots(3, 1, figsize=(12, 9))
for ax,label,series in [(axes[0],'Vorher: gedämpfter Oszillator, 1-s-Ticks',before[1]),(axes[1],'Jetzt: zufälliger Trend ohne feste Periode, 0,5-s-Ticks',after[1])]:
    ax.plot([r[0]/60 for r in series],[r[1] for r in series],linewidth=.75,color='#8a5020')
    ax.axhline(1,color='#586572',linestyle='--',linewidth=.8)
    ax.set(title=label,xlim=(0,30),ylim=(.4,1.7),ylabel='Kurs')
    ax.grid(alpha=.15)
zoom=[r for r in after[1] if r[0]<=300]
ax=axes[2]
for second in range(0,300,3):
    group=[r for r in zoom if second<r[0]<=second+3]
    if not group: continue
    if group[0][2]: ax.axvspan(second/60,(second+3)/60,color='#cdd5e3',alpha=.5,linewidth=0)
    prices=[r[1] for r in group]; o,c=prices[0],prices[-1];color='#42805b' if c>=o else '#b7503d'
    x=(second+1.5)/60
    ax.plot([x,x],[min(prices),max(prices)],color=color,linewidth=.7)
    ax.add_patch(Rectangle((x-1.0/60,min(o,c)),2./60,max(abs(c-o),.001),facecolor=color,edgecolor=color,linewidth=.5))
ax.axhline(1,color='#586572',linestyle='--',linewidth=.8)
ax.set(title='Neue 3-s-Kerzen · erste fünf Minuten · Nacht grau hinterlegt',xlim=(0,5),ylabel='Kurs')
for ax in axes: ax.set_xlabel('Spielzeit in Minuten')
fig.tight_layout();fig.savefig(folder/'market-before-after.png');fig.savefig(folder/'market-before-after.svg');plt.close(fig)

metrics={}
for label, samples in [('before',before),('after',after)]:
    result={name:[0.,0.] for name in ['clear_day','cloudy_day','night']}
    for series in samples.values():
        previous=1.
        for sec,price,night,cloud in series:
            name='night' if night else ('cloudy_day' if cloud else 'clear_day')
            result[name][0]+=abs(price-previous);result[name][1]+=.5;previous=price
    metrics[label]={name:movement/seconds if seconds else 0 for name,(movement,seconds) in result.items()}
(folder/'market-trace-volatility.json').write_text(json.dumps(metrics,indent=2)+'\n')
print(json.dumps(metrics,indent=2))
