#!/usr/bin/env python3
"""Keep docs/PROGRESS.md, its issues and the bars (also in README.md) in step.

progress.py                    redraw the bars from the checkboxes
progress.py pull ISSUES.json   set linked checkboxes from the issues, then redraw
progress.py push ISSUES.json   print "close N" / "reopen N" for issues that differ from the checkboxes
ISSUES.json: gh issue list --state all --limit 500 --json number,state,stateReason
"""
import json, pathlib, re, sys
root = pathlib.Path(__file__).resolve().parent.parent
NAMES = {'mvp': 'Towards the MVP', 'harian': 'Ready for daily use'}
BOX = re.compile(r'^(\s*[-*] \[)([ xX])(\].*?/issues/(\d+)\))', re.M)

def bar(text, key):
    part = re.search(f'<!-- {key} -->(.*?)<!-- /{key} -->', text, re.S)[1]
    marks = re.findall(r'^\s*[-*] \[([ xX])\]', part, re.M)
    done = sum(m != ' ' for m in marks)
    pct = done * 100 // len(marks)
    return f"**{NAMES[key]}: {pct}%** `{'█' * (pct // 5)}{'░' * (20 - pct // 5)}` {done} of {len(marks)} steps"

def redraw(text, source):
    return re.sub(r'(<!-- bar:(\w+) -->).*?(<!-- /bar -->)', lambda m: f'{m[1]}\n{bar(source, m[2])}\n{m[3]}', text, flags=re.S)

def states(issues):
    return {i['number']: i['state'] == 'CLOSED' and i['stateReason'] == 'COMPLETED' for i in issues}

def pull(text, issues):
    done = states(issues)
    return BOX.sub(lambda m: m[1] + ('x' if done.get(int(m[4]), m[2] != ' ') else ' ') + m[3], text)

def push(text, issues):
    closed, done = {i['number']: i['state'] == 'CLOSED' for i in issues}, states(issues)
    boxes = ((int(m[4]), m[2] != ' ') for m in BOX.finditer(text))
    return [f"{'close' if ticked else 'reopen'} {n}" for n, ticked in boxes if n in done and done[n] != ticked and closed[n] != ticked]

demo = '<!-- bar:mvp -->old<!-- /bar --><!-- mvp -->\n- [x] a\n- [ ] b [#1](u/issues/1)\n- [X] c [#2](u/issues/2)\n- [ ] d\n<!-- /mvp -->'
known = [dict(number=1, state='CLOSED', stateReason='COMPLETED'), dict(number=2, state='OPEN', stateReason='')]
assert '50%' in redraw(demo, demo) and '2 of 4' in redraw(demo, demo) and 'old' not in redraw(demo, demo)
assert '[x] b' in pull(demo, known) and '[ ] c' in pull(demo, known) and '[x] a' in pull(demo, known)
assert push(demo, known) == ['reopen 1', 'close 2'] and push(pull(demo, known), known) == []

if __name__ == '__main__':
    mode, issues = (sys.argv[1], json.loads(pathlib.Path(sys.argv[2]).read_text('utf-8'))) if len(sys.argv) == 3 else ('', [])
    page = root / 'docs/PROGRESS.md'
    source = page.read_text('utf-8')
    if mode == 'push': print(*push(source, issues), sep='\n'); sys.exit()
    if mode == 'pull': source = pull(source, issues)
    page.write_bytes(redraw(source, source).encode())
    readme = root / 'README.md'
    readme.write_bytes(redraw(readme.read_text('utf-8'), source).encode())
