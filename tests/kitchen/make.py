#!/usr/bin/env python3
"""The kitchen: a small notebook that cooks. Writes notes.json beside itself;

    python3 tests/kitchen/make.py
    ./build.sh --store tests/kitchen/notes.json --out kitchen.html

Recipes lie on one die, the week on another. What makes it more than a pile of
recipes is written in the notebook itself, on two sheets tagged `workings`:
a macro that scales quantities to the number of eaters, a counter for them, a
timer, a filter, a sum, a command and a way out. (**⋯ → hide how it works**
puts those sheets out of sight; the program on them goes on running.)
"""
import json, os

F = '```'

KITCHEN = r'''// what the other blocks share: how many eat, and a quantity for that many
const num = (s) => { const f = /^(\d+)\s*\/\s*(\d+)$/.exec(s.trim()); return f ? f[1] / f[2] : parseFloat(s.replace(',', '.')); };
const nice = (v) => (v >= 100 ? Math.round(v / 5) * 5 : v >= 10 ? Math.round(v) : Math.round(v * 4) / 4);
kubushka.provide('kitchen', {
  // "200 g" for `by` times as many: "300 g"
  amount: (text, by) => { const m = /^\s*([\d.,]+(?:\s*\/\s*\d+)?)\s*(.*)$/.exec(text); return m ? kubushka.number(nice(num(m[1]) * by)) + (m[2] ? ' ' + m[2].trim() : '') : text.trim(); },
  // the recipe says for how many it is written
  serves: (text) => +(/serves:?\s*(\d+)/i.exec(text) || [0, 4])[1],
  // the note tagged #eaters says how many eat today
  eaters: async () => { const n = (await kubushka.notes('#eaters is:note'))[0]; return n ? +(/\{\{eaters:\s*(\d+)/i.exec(n.text) || [0, 4])[1] : 4; },
});
const kitchen = kubushka.use('kitchen');
kubushka.macro('q', async (args, ctx) => {
  const recipe = await kubushka.note(ctx.block);
  return '**' + kitchen.amount(args, (await kitchen.eaters()) / kitchen.serves(recipe ? recipe.text : '')) + '**';
});
kubushka.widget('eaters', (args, g) => {
  const n = Math.max(1, parseInt(args, 10) || 4);
  g.size(150, 40);
  g.rect(1, 4, 38, 32, { stroke: 'ink', round: 8 });
  g.text('−', 20, 27, { size: 22, align: 'center' });
  g.text(String(n), 75, 29, { size: 24, bold: true, align: 'center' });
  g.rect(111, 4, 38, 32, { stroke: 'ink', round: 8 });
  g.text('+', 130, 27, { size: 22, align: 'center' });
}, (args, at) => {
  const n = Math.max(1, parseInt(args, 10) || 4);
  return String(at.x < at.w / 3 ? Math.max(1, n - 1) : at.x > (2 * at.w) / 3 ? Math.min(24, n + 1) : n);
});'''

TIMER = r'''// {{timer: 12 min}}: a tap starts it, another stops it; when it ends is written into the note
const seconds = (args) => { const m = /([\d.,]+)\s*(s|sec|min|h)?/i.exec(args) || []; return Math.round(parseFloat((m[1] || '1').replace(',', '.')) * ({ s: 1, sec: 1, h: 3600 }[(m[2] || 'min').toLowerCase()] || 60)); };
kubushka.widget('timer', (args, g, ctx) => {
  const all = seconds(args.replace(/@\d+/, '')), end = +(/@(\d+)/.exec(args) || [0, 0])[1];
  const left = end ? Math.max(0, end - Math.floor(Date.now() / 1000)) : all;
  const face = Math.floor(left / 60) + ':' + String(left % 60).padStart(2, '0');
  g.size(170, 40);
  if (end && left) g.rect(3, 7, 164 * (left / all), 26, { fill: 'faint', round: 13, alpha: 0.5 });
  g.rect(1, 4, 168, 32, { stroke: 'ink', round: 16, width: end && !left ? 3 : 1 });
  g.text(end ? (left ? '❚❚  ' + face : '✓  done') : '▶  ' + face, 85, 27, { size: 18, align: 'center', bold: end && !left });
  if (end && left) ctx.again(1);
}, (args) => {
  const plain = args.replace(/\s*@\d+\s*$/, '');
  return /@\d+/.test(args) ? plain : plain + ' @' + (Math.floor(Date.now() / 1000) + seconds(plain));
});
// ready-in:30 in any list: what says "time: 25 min" and takes no longer
kubushka.filter('ready-in', (thing, arg) => { const m = /time:\s*(\d+)/.exec(thing.text); return !!m && +m[1] <= (+arg || 30); });
// {{bill: filter}}: the prices - numbers with their € - of what the filter finds
kubushka.calc('bill', (numbers, things) => {
  const sum = things.reduce((a, t) => a + +((/(\d+(?:[.,]\d+)?)\s*€/.exec(t.text) || [0, '0'])[1].replace(',', '.')), 0);
  return kubushka.number(Math.round(sum * 100) / 100) + ' €';
});'''

LIST = r'''const kitchen = kubushka.use('kitchen');
// with a recipe in hand: its quantities, for today's eaters, as things to buy
kubushka.command('Onto the shopping list', async (ctx) => {
  const recipe = ctx.note && (await kubushka.note(ctx.note.id));
  if (!recipe || !/#recipe\b/i.test(recipe.text)) return kubushka.say('Take a recipe in hand first.');
  const found = (await kubushka.notes('#shopping-list is:note'))[0];
  const list = found && (await kubushka.note(found.id));
  if (!list) return kubushka.say('There is no note tagged #shopping-list.');
  const by = (await kitchen.eaters()) / kitchen.serves(recipe.text);
  const title = recipe.text.split('\n')[0].replace(/^#+\s*/, '').replace(/\s*#\S+/g, '').trim();
  const lines = recipe.text.split('\n').map((l) => /^\s*[-*]\s+\{\{q:\s*([^}]*)\}\}\s*(.*)$/.exec(l)).filter(Boolean)
    .map((m) => '- [ ] ' + kitchen.amount(m[1], by) + ' ' + m[2].trim() + ' (' + title + ')');
  if (!lines.length) return kubushka.say('This note has no quantities.');
  await kubushka.change(list.id, list.text.replace(/\s+$/, '') + '\n' + lines.join('\n'));
  kubushka.say(lines.length + ' things onto the shopping list');
});
// what is still to buy, as a plain file a phone can keep or pass on
kubushka.exporter('Shopping list for the phone', { ext: 'txt', mime: 'text/plain', filter: 'is:todo sheet:#shopping' }, (things) =>
  'Shopping\n\n' + things.map((t) => '☐ ' + t.text.replace(/^\s*[-*]\s*\[.?\]\s*/, '')).join('\n') + '\n');'''


def recipe(name, day, serves, time, about, things, steps):
    lines = [f'# {name}', f'*{about}*', f'serves: {serves} · time: {time} min · #recipe #{day}', '']
    lines += [f'- {{{{q: {q}}}}} {what}' if q else f'- {what}' for q, what in things]
    lines.append('')
    for i, s in enumerate(steps, 1):
        if isinstance(s, tuple):
            lines += [f'{i}. {s[0]}', f'{{{{timer: {s[1]}}}}}']
        else:
            lines.append(f'{i}. {s}')
    return '\n'.join(lines)


RECIPES = [
    recipe('Pancakes', 'sun', 4, 25, 'Thin ones, for rolling up.', [('250 g', 'flour'), ('3', 'eggs'), ('500 ml', 'milk'), ('1 pinch', 'salt'), ('30 g', 'butter, for the pan')],
           ['Whisk flour, eggs, milk and salt until smooth.', ('Let the batter rest.', '10 min'), 'Fry thin pancakes in a little butter, about a minute a side.']),
    recipe('Tomato soup', 'mon', 4, 30, 'From tins, and none the worse for it.', [('1', 'onion'), ('2', 'cloves of garlic'), ('800 g', 'tinned tomatoes'), ('400 ml', 'stock'), ('2 tbsp', 'olive oil'), ('', 'salt, pepper, a little sugar')],
           ['Soften onion and garlic in the oil.', ('Add tomatoes and stock, and simmer.', '15 min'), 'Blend, and season.']),
    recipe('Lentil dal', 'wed', 4, 35, 'Red lentils fall apart by themselves.', [('300 g', 'red lentils'), ('1', 'onion'), ('1 tbsp', 'curry powder'), ('400 ml', 'coconut milk'), ('600 ml', 'water'), ('1', 'lime')],
           ['Fry the onion with the curry powder.', ('Add lentils, coconut milk and water, and simmer.', '20 min'), 'Season with lime and salt.']),
    recipe('Roast vegetables', 'fri', 4, 50, 'One tray, and the oven does the work.', [('800 g', 'potatoes'), ('400 g', 'carrots'), ('2', 'red onions'), ('3 tbsp', 'olive oil'), ('1 tsp', 'thyme')],
           ['Heat the oven to 200 °C.', 'Cut everything into pieces of one size, and toss with oil, thyme and salt.', ('Roast, turning once.', '40 min')]),
    recipe('Garlic spaghetti', 'later', 2, 15, 'For when there is nothing in the house.', [('200 g', 'spaghetti'), ('4', 'cloves of garlic'), ('4 tbsp', 'olive oil'), ('1/2 tsp', 'chilli flakes'), ('', 'parsley, if there is any')],
           [('Boil the spaghetti in well salted water.', '9 min'), 'Meanwhile warm garlic and chilli gently in the oil; it must not brown.', 'Toss the pasta in the oil with a little of its water.']),
    recipe('Fried rice', 'later', 4, 20, 'Best with rice from the day before.', [('600 g', 'cooked rice'), ('3', 'eggs'), ('200 g', 'peas'), ('4', 'spring onions'), ('3 tbsp', 'soy sauce'), ('2 tbsp', 'oil')],
           ['Scramble the eggs in half the oil, and set them aside.', ('Fry rice and peas in the rest, hot and without stirring too much.', '6 min'), 'Fold in eggs, spring onions and soy sauce.']),
]

ids = iter(range(1, 10_000))
def note(x, y, w, size, text): return [next(ids), x, y, w, size, text]
def face(notes, tags=''): return ({'t': tags} if tags else {}) | {'b': notes, 's': []}

cover = face([
    note(0.08, 0.07, 0.84, 0.021, '# Kitchen\nSix recipes lie on the die in the middle of this sheet — zoom in, or follow a link: '
         + ' · '.join(f'[[{r.splitlines()[0][2:]}]]' for r in RECIPES)
         + '.\nThe week is planned on the next sheet, [[This week]]; what is to be bought stands on the [[Shopping list]].'),
    note(0.07, 0.36, 0.32, 0.02, '## Eaters\nHow many eat today? Every quantity in every recipe follows. #eaters\n{{eaters: 4}}'),
    note(0.62, 0.36, 0.32, 0.02, '## What shall we cook?\n{{roll: #recipe}}\n\n## On the table in half an hour\n{{list: #recipe ready-in:30}}'),
    note(0.07, 0.68, 0.32, 0.02, '## The kettle\n{{timer: 3 min}}'),
    note(0.62, 0.72, 0.32, 0.017, 'With a recipe in hand, **⋯ → ▸ Onto the shopping list** writes down what it needs, for as many as eat.\n\nHow all of this is made: [[How this kitchen works]].'),
])
week_hint = face([note(0.08, 0.07, 0.84, 0.021, '# The week\nOn the die in the middle: the plan of [[This week]], and the [[Shopping list]] with its bill.')])
recipes = [face([note(0.07, 0.06, 0.34, 0.0185, r)], 'recipes') for r in RECIPES]
plan = face([
    note(0.05, 0.06, 0.9, 0.0165, '# This week\nCarry a recipe to its day — or send it there with « and ».\n\n{{board: later mon tue wed thu fri sat sun is:note #recipe}}'),
    note(0.07, 0.66, 0.34, 0.019, '## Quick ones\n{{list: #recipe ready-in:30}}'),
    note(0.62, 0.66, 0.32, 0.019, '## Undecided?\n{{roll: #recipe #later}}'),
], 'week')
shopping = face([
    note(0.07, 0.07, 0.34, 0.02, '# Shopping list\n*What is still to buy.* #shopping-list\n- [ ] 1 l milk 1.15 €\n- [ ] 6 eggs 2.40 €\n- [ ] bread 2.80 €\n- [x] coffee 5.90 €'),
    note(0.62, 0.07, 0.32, 0.02, '## The bill\n{{bill: is:todo sheet:here}} still to pay.\n\nA price is a number with its € after it; what is ticked off no longer counts.\n\n**⋯ → ▸ Shopping list for the phone** saves what is still open as a plain file.'),
], 'shopping')
works1 = face([
    note(0.06, 0.06, 0.88, 0.0175, '# How this kitchen works\nNothing here is built into the notebook: it is written in it, as program in fenced blocks on this sheet and the next. Both sheets are tagged `workings`, so **⋯ → hide how it works** puts them out of sight — and the program goes on running.\n\n{{modules}}'),
    note(0.05, 0.42, 0.37, 0.0135, f'## Quantities and eaters\nA recipe says `serves: 4` and writes its quantities as `{{{{q: 250 g}}}}`. The note tagged `#eaters` holds the counter, `{{{{eaters: 4}}}}`, whose number a tap changes in the text of the note.\n\n{F}module\n{KITCHEN}\n{F}'),
    note(0.6, 0.42, 0.36, 0.0135, f'## Timer, filter, bill\n`{{{{timer: 12 min}}}}` counts down once tapped; `ready-in:30` finds what says `time:` and takes no longer; `{{{{bill: filter}}}}` adds up prices.\n\n{F}module\n{TIMER}\n{F}'),
], 'workings')
works2 = face([
    note(0.06, 0.06, 0.88, 0.0145, f'## Onto the list, and out\nA command and a way out are things only a plugin may make: they act on the notebook. Both appear under **⋯**, marked ▸.\n\n{F}plugin\n{LIST}\n{F}'),
], 'workings')

store = {
    'v': 1, 'stamp': '', 'rev': 1, 'lang': 'en', 'next': next(ids), 'cam': {'base': 0, 'q': [1, 0, 0, 0], 'k': 1, 't': [0, 0]},
    'dice': [
        {'f': [cover, week_hint, 0, 0, works2, works1]},
        {'p': [0, 0], 'q': [1, 0, 0, 0], 'f': recipes},
        {'p': [0, 1], 'q': [1, 0, 0, 0], 'f': [plan, shopping, 0, 0, 0, 0]},
    ],
    'sk': [],
}
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'notes.json')
json.dump(store, open(out, 'w'), ensure_ascii=False, separators=(',', ':'))
print(out, len(RECIPES), 'recipes,', store['next'] - 1, 'notes')
