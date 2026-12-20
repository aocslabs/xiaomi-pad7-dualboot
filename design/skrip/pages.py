from draw import *
import json
def goto(name):
    ps=json.loads(next(c['text'] for c in run('page.list')['content'] if c['type']=='text'))
    hit=[p['id'] for p in ps if p['name']==name]
    if hit: run('page.select',id=hit[0])
    else: run('page.add',name=name)
