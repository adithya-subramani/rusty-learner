from collections import Counter
from datetime import date, timedelta, datetime, timezone
from pathlib import Path
import subprocess

end = datetime.now(timezone.utc).date()
start = end - timedelta(days=364)
first = start - timedelta(days=start.weekday())
counts = Counter(subprocess.check_output(['git','log','--format=%cs','--invert-grep','--grep=^docs: update activity heatmap$'], text=True).splitlines())
colors = ['#23262d','#56331f','#93502b','#c56b36','#e88b53']
parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 230" role="img" aria-label="Repository commit activity">','<rect width="960" height="230" rx="16" fill="#101216"/>']
def label(x,y,s,size=12,color='#a3a7b0'):
    parts.append(f'<text x="{x}" y="{y}" font-family="monospace" font-size="{size}" fill="{color}">{s}</text>')
label(28,28,'RUSTY-LEARNER / TELEMETRY',12,'#e88b53')
label(28,56,'Development activity',22,'#eeeeee')
label(730,55,'LAST 365 DAYS')
last_month = None
for i in range((end-first).days+1):
    d=first+timedelta(days=i)
    if d<start: continue
    x=58+(i//7)*16; y=88+(i%7)*16
    if d.month != last_month:
        label(x,80,d.strftime('%b'),10); last_month=d.month
    n=counts[d.isoformat()]; level=0 if not n else 1 if n==1 else 2 if n<=3 else 3 if n<=6 else 4
    parts.append(f'<rect x="{x}" y="{y}" width="12" height="12" rx="2" fill="{colors[level]}"><title>{d}: {n} commits</title></rect>')
for j,s in [(0,'Mon'),(2,'Wed'),(4,'Fri')]: label(26,98+j*16,s,10)
values=[counts[(start+timedelta(days=i)).isoformat()] for i in range(365)]
label(28,215,f'{sum(values)} commits / {sum(n>0 for n in values)} active days')
label(742,215,'Less',11)
for i,c in enumerate(colors): parts.append(f'<rect x="{780+i*16}" y="204" width="12" height="12" rx="2" fill="{c}"/>')
label(866,215,'More',11)
parts.append('</svg>')
Path('assets').mkdir(exist_ok=True)
Path('assets/activity.svg').write_text('\n'.join(parts),encoding='utf-8')
