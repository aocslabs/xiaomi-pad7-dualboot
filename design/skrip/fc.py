import subprocess,json
class FC:
    """Drive the open FigCraft window through `figcraft-cli mcp --attach`."""
    def __init__(s,port=47800):
        s.p=subprocess.Popen(['figcraft-cli','mcp','--attach',str(port)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL); s.n=0
        s.rpc('initialize',protocolVersion='2024-11-05',capabilities={},clientInfo={'name':'brand','version':'1'}); s.send({'jsonrpc':'2.0','method':'notifications/initialized'})
    def send(s,o): s.p.stdin.write((json.dumps(o)+'\n').encode()); s.p.stdin.flush()
    def rpc(s,m,**p):
        s.n+=1; s.send({'jsonrpc':'2.0','id':s.n,'method':m,'params':p})
        while True:
            r=json.loads(s.p.stdout.readline())
            if r.get('id')==s.n:
                if 'error' in r: raise RuntimeError(str(r['error'])[:600])
                return r['result']
    def tool(s,name,**a):
        r=s.rpc('tools/call',name=name,arguments=a)
        if r.get('isError'): raise RuntimeError(name+' '+str(r['content'])[:700])
        return r
