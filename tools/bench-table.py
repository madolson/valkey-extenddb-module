import sys,re,os
def parse(path):
    rows={}
    for l in open(path):
        if not l.startswith('| ') or l.startswith('| Workload') : continue
        c=[x.strip() for x in l.strip().strip('|').split('|')]
        if len(c)<12: continue
        w,knee,step,off,ach,p50,p99=c[0],c[1],c[2],c[3],c[4],c[5],c[6]
        r=rows.setdefault(w,{'knee':knee,'fixed':[]})
        if step=='fixed': r['fixed'].append((off,p50,p99,c[11]))
    return rows
cols=sys.argv[1:]
data={c:parse(c) for c in cols}
ws=sorted(set().union(*[d.keys() for d in data.values()]))
print('| Workload | '+' | '.join(os.path.dirname(c).replace('/summary.md','') for c in cols)+' |')
print('|---|'+'---|'*len(cols))
for w in ws:
    cells=[]
    for c in cols:
        r=data[c].get(w)
        if not r: cells.append('-'); continue
        f=r['fixed'][0] if r['fixed'] else ('','','','')
        k=r['knee'].split(' (')[0]
        cells.append(f"{k}; {f[1]} / {f[2]} ms at {f[0]}")
    print(f"| {w} | "+' | '.join(cells)+' |')
