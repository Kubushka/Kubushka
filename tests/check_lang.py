#!/usr/bin/env python3
"""Check a translation (src/lang/<code>.rs) against the English one, without compiling.

    python3 tests/check_lang.py fa

Looks at what the compiler and the unit tests would trip over: missing or extra
texts, placeholders, stray backticks, links that lead nowhere.
"""
import re, sys, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def fields(code):
    """The texts of a language: those of the interface, those that tell how it works, and those of the first notes."""
    src = open(os.path.join(ROOT, 'src', 'lang', code + '.rs'), encoding='utf-8').read()
    card, cut = src.find('help: Help {'), src.find('seed: Seed {')
    if not 0 < card < cut:
        sys.exit(f'{code}: no `help: Help {{`, or no `seed: Seed {{` after it')
    parts = []
    for part in (src[:card], src[card:cut], src[cut:]):
        out = {}
        # a field: eight blanks, a name, a colon, then a string or a number up to `,\n`
        for m in re.finditer(r'\n        (\w+): ("(?:[^"\\]|\\.)*"|[0-9.]+),', part):
            if m.group(1) in out:
                sys.exit(f'{code}: {m.group(1)} is there twice')
            out[m.group(1)] = m.group(2)
        parts.append(out)
    head = re.search(r'code: "(\w+)",\s*name: "([^"]+)",\s*rtl: (true|false)', src)
    return parts[0], parts[1], parts[2], head

def text(lit):
    return lit[1:-1].replace('\\"', '"').replace('\\\\', '\\')

def prose(t):
    """A note without its code: fenced blocks and code spans taken out."""
    t = re.sub(r'```.*?```', '', t, flags=re.S)
    return re.sub(r'`[^`\n]*`', '', t)

def main(code):
    en_ui, en_help, en_seed, _ = fields('en')
    ui, told, seed, head = fields(code)
    bad = []
    if not head or head.group(1) != code:
        bad.append(f'the file must say code: "{code}", then name, then rtl')
    for mine, theirs, what in ((ui, en_ui, 'ui'), (told, en_help, 'help'), (seed, en_seed, 'seed')):
        for k in theirs:
            if k not in mine:
                bad.append(f'missing in {what}: {k}')
        for k in mine:
            if k not in theirs:
                bad.append(f'not in the English {what}: {k}')
    if bad:
        print('\n'.join(bad)); sys.exit(1)
    for k, a, b in [(k, text(e[k]), text(t[k])) for e, t in ((en_ui, ui), (en_help, told)) for k in e]:
        if not b.strip():
            bad.append(f'{k}: empty')
        if a.count('{}') != b.count('{}'):
            bad.append(f'{k}: needs {a.count("{}")} times {{}}')
        if '\n' in b:
            bad.append(f'{k}: one line only')
    for k in ['write', 'draw', 'lasso', 'back', 'find', 'today', 'home', 'overview', 'save', 'attach']:
        if len(text(ui[k])) > 14:
            bad.append(f'{k}: a button of the tool bar - keep it short (one word)')
    en, tr = en_seed, seed
    notes = {k: text(tr[k]) for k in tr if tr[k].startswith('"')}
    heads = set()
    for k, t in notes.items():
        for line in t.split('\n'):
            m = re.match(r'#{1,6} (.+)$', line)
            if m:
                heads.add(m.group(1).strip().lower())
    names = heads | {notes['spiral'].lower(), notes['home'].lower(), notes['motto'].lower()}
    for k in ['home', 'motto']:
        if notes[k].lower() not in heads:
            bad.append(f'{k}: "{notes[k]}" must be the heading of a note')
    if re.search(r'\s', notes['motto']) or re.search(r'\s', notes['sheet_tag']):
        bad.append('motto and sheet_tag are used as #tags: one word each, no blanks')
    for k, t in notes.items():
        if k in ('home', 'motto', 'spiral', 'sheet_tag'):
            continue
        en_t = text(en[k])
        if t.count('`') % 2:
            bad.append(f'{k}: an odd number of backticks (write the word for it, not the sign)')
        if t.count('```') != en_t.count('```'):
            bad.append(f'{k}: fenced blocks differ from the English')
        if en_t.count('\n![') != t.count('\n![') or en_t.count('{{list:') != t.count('{{list:'):
            bad.append(f'{k}: the lines that embed or list something must stay')
        if len(re.findall(r'^#{1,6} ', t, flags=re.M)) != len(re.findall(r'^#{1,6} ', en_t, flags=re.M)):
            bad.append(f'{k}: headings differ from the English')
        if len(re.findall(r'^\s*- ', t, flags=re.M)) != len(re.findall(r'^\s*- ', en_t, flags=re.M)):
            bad.append(f'{k}: list lines differ from the English')
        p = prose(t)
        for m in re.finditer(r'\[\[([^\]|]+)(?:\|[^\]]*)?\]\]', p):
            if m.group(1).strip() and m.group(1).strip().lower() not in names:
                bad.append(f'{k}: [[{m.group(1)}]] leads nowhere - no note has that heading')
        for m in re.finditer(r'(?:^|\s)#([^\s#.,;:!?*)]+)', p):
            # (the tags the board sets its columns by are tags and no more)
            if m.group(1).lower() not in names and not re.match(r'#*$', m.group(1)) and m.group(1) not in ('todo', 'doing', 'done'):
                bad.append(f'{k}: #{m.group(1)} is a tag that leads nowhere')
    if '{{list: is:todo}}' not in notes['lists'].split('\n'):
        bad.append('lists: the line {{list: is:todo}} must stand on its own, unchanged')
    for word in ['is:note', 'is:task', 'is:todo', 'is:done', 'is:sheet', 'is:drawing', 'sheet:here', 'die:here', 'limit:5']:
        if word not in notes['lists']:
            bad.append(f'lists: {word} is a word of the filter language and stays as it is')
    tag, motto = notes['sheet_tag'], notes['motto']
    if f'.sheet[data-tag="{tag}"]' not in notes['sheets'] or f'sheet:#{tag}' not in notes['sheets']:
        bad.append('sheets: the style sheet and the examples must use sheet_tag')
    if f'[data-tag="{motto}"]' not in notes['styles'] or f'#{motto}' not in notes['styled']:
        bad.append('styles/styled: they must use the motto as the tag')
    if '- [ ] ' not in notes['writing'] or '- [x] ' not in notes['writing']:
        bad.append('writing: keep one open and one done task')
    for k in ['write', 'draw', 'lasso', 'back', 'find', 'today', 'home', 'overview', 'attach']:
        if text(ui[k]) not in notes['keys']:
            bad.append(f'keys: name the tool as its button does: {text(ui[k])}')
    if bad:
        print('\n'.join(bad)); sys.exit(1)
    print(f'{code}: well')

if __name__ == '__main__':
    main(sys.argv[1])
