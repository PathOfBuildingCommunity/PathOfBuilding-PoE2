import json, os, re, sys
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..')).replace('\\', '/')
OUT = ROOT + '/crates/pob-app/src/tabs/calcs/sections/'
d = json.load(open(sys.argv[1], encoding='utf-8'))
src = open(ROOT + '/src/Modules/CalcSections.lua', encoding='utf-8').read()
sec_colour = dict(re.findall(r'^\{ \d, "(\w+)", \d, colorCodes\.(\w+)', src, re.M))
BG = {"^x071907": "MAINHANDBG", "^x070719": "OFFHANDBG", "^x151e26": "CHILLBG", "^x0c262b": "FREEZEBG",
      "^x191732": "SHOCKBG", "^x270b00": "SCORCHBG", "^x00122b": "BRITTLEBG", "^x261500": "SAPBG"}

def fill_convert(t):
    out = []
    for ty in ["Physical", "Lightning", "Cold", "Fire", "Chaos"]:
        out += ["Skill%sDamageConvertTo%s" % (t, ty), "SkillDamageGainAs" + ty, "Skill%sDamageGainAs%s" % (t, ty),
                "%sDamageConvertTo%s" % (t, ty), "DamageGainAs" + ty, "%sDamageGainAs%s" % (t, ty), "DamageGainIsOnly" + ty]
        if ty not in ("Chaos", "Physical"):
            out += ["ElementalDamageConvertTo" + ty, "ElementalDamageGainAs" + ty]
    return out
NAMED = {
    'PHYSICAL_HIT_TAKEN': ["DamageTaken", "PhysicalDamageTaken", "CurseEffectOnSelf", "Armour", "IgnoreArmour"],
    'LIGHTNING_HIT_TAKEN': ["DamageTaken", "LightningDamageTaken", "ElementalDamageTaken", "LightningResist", "ElementalResist", "CurseEffectOnSelf"],
    'COLD_HIT_TAKEN': ["DamageTaken", "ColdDamageTaken", "ElementalDamageTaken", "ColdResist", "ElementalResist", "CurseEffectOnSelf"],
    'FIRE_HIT_TAKEN': ["DamageTaken", "FireDamageTaken", "ElementalDamageTaken", "FireResist", "ElementalResist", "CurseEffectOnSelf"],
    'CHAOS_HIT_TAKEN': ["DamageTaken", "ChaosDamageTaken", "ChaosResist", "CurseEffectOnSelf"],
}
for t in ["Physical", "Lightning", "Cold", "Fire", "Chaos"]:
    NAMED[t.upper() + '_CONVERT'] = fill_convert(t)
used_named = set()

def q(s):
    return json.dumps(s, ensure_ascii=False)
def lst(v):
    if isinstance(v, dict): v = []
    for name, l in NAMED.items():
        if l == v:
            used_named.add(name)
            return name
    return '&[' + ', '.join(q(x) for x in v) + ']'
def conds(o):
    s = ''
    for k, m in [('flag', 'flag'), ('notFlag', 'not_flag'), ('playerFlag', 'player_flag'), ('skillData', 'skill_data'),
                 ('notSkillData', 'not_skill_data'), ('haveOutput', 'have')]:
        if k in o: s += '.%s(%s)' % (m, q(o[k]))
    for k, m in [('flagList', 'flag_list'), ('notFlagList', 'not_flag_list')]:
        if k in o: s += '.%s(%s)' % (m, lst(o[k]))
    return s
MT = {'BASE': 'base', 'INC': 'inc', 'MORE': 'more', 'OVERRIDE': 'overrides'}
def entry(e):
    if 'breakdown' in e and 'modName' not in e and 'modNameList' not in e:
        s = 'bd(%s)' % q(e['breakdown'])
    elif 'modName' in e:
        s = 'm(%s)' % q(e['modName'])
    elif 'modNameList' in e:
        s = 'ml(%s)' % lst(e['modNameList'])
    else:
        s = 'E'
    if 'breakdown' in e and ('modName' in e or 'modNameList' in e):
        s += '.breakdown(%s)' % q(e['breakdown'])
    if 'label' in e: s += '.label(%s)' % q(e['label'])
    if 'modType' in e: s += '.%s()' % MT[e['modType']]
    if 'cfg' in e: s += '.cfg(%s)' % q(e['cfg'])
    if e.get('enemy'): s += '.enemy()'
    if 'actor' in e: s += '.actor(%s)' % q(e['actor'])
    if 'modSource' in e: s += '.source(%s)' % q(e['modSource'])
    if e.get('gearOnly'): s += '.gear_only()'
    s += conds(e)
    return s
def cell(c, ind):
    es = c['entries'] if isinstance(c['entries'], list) else []
    if 'format' not in c and not es:
        return 'C0'
    fmt = q(c['format']) if 'format' in c else 'None'
    if not es:
        return 'c(%s, &[])' % fmt
    parts = [entry(e) for e in es]
    one = 'c(%s, &[%s])' % (fmt, ', '.join(parts))
    if len(one) + ind < 150:
        return one
    pad = ' ' * (ind + 4)
    return 'c(%s, &[\n%s%s,\n%s])' % (fmt, pad, (',\n' + pad).join(parts), ' ' * ind)
def row(r, ind):
    cells = [cell(c, ind + 4) for c in (r['cells'] if isinstance(r['cells'], list) else [])]
    head = 'row(%s, ' % q(r['label']) if 'label' in r else 'row0('
    tail = ')'
    tail += conds(r)
    if 'color' in r: tail += '.color(%s)' % q(r['color'])
    if 'bgCol' in r: tail += '.bg(%s)' % ('colour::' + BG[r['bgCol']] if r['bgCol'] in BG else q(r['bgCol']))
    if 'textSize' in r: tail += '.text_size(%d)' % r['textSize']
    one = head + '&[' + ', '.join(cells) + ']' + tail
    if len(one) + ind < 150 and '\n' not in one:
        return one
    pad = ' ' * (ind + 4)
    return head + '&[\n' + pad + (',\n' + pad).join(cells) + ',\n' + ' ' * ind + ']' + tail
def sub(s, ind):
    dd = s['data']
    rows = [row(r, ind + 4) for r in (dd['rows'] if isinstance(dd['rows'], list) else [])]
    pad = ' ' * (ind + 4)
    if rows:
        out = 'sub(%s, &[\n%s%s,\n%s])' % (q(s['label']), pad, (',\n' + pad).join(rows), ' ' * ind)
    else:
        out = 'sub(%s, &[])' % q(s['label'])
    if s['defaultCollapsed']: out += '.collapsed()'
    if 'extra' in dd: out += '.extra(%s)' % q(dd['extra'])
    if 'colWidth' in dd: out += '.col_width(%d)' % dd['colWidth']
    out += conds(dd)
    return out
def const_name(i):
    return re.sub(r'(?<!^)(?=[A-Z])', '_', i).upper()
def section(s):
    subs = [sub(x, 4) for x in s['subs']]
    return 'pub(super) const %s: Section = sec(%d, %s, %d, %s, &[\n    %s,\n]);\n' % (
        const_name(s['id']), s['width'], q(s['id']), s['group'], 'colour::' + sec_colour[s['id']], ',\n    '.join(subs))
FILES = {
    'offence_hit': ('Hit damage, empowered (warcry) stats and damage over time.', ['HitDamage', 'Warcries', 'Dot']),
    'offence_stats': ('Speed, crits, impale, skill type stats and accuracy.', ['Speed', 'Crit', 'Impale', 'SkillTypeStats', 'HitChance']),
    'ailments': ('Ailments, leech and other offensive effects.', ['Bleed', 'Poison', 'Ignite', 'Decay', 'LeechGain', 'EleAilments', 'MiscEffects']),
    'defence': ('Attributes, pools and defences.', ['Attributes', 'Life', 'Mana', 'Spirit', 'EnergyShield', 'Ward', 'Resist', 'Armour', 'Evasion', 'DamageAvoidance', 'Flasks', 'Rage', 'Charges', 'MiscDefences']),
    'damage_taken': ('The damage taken section.', ['DamageTaken']),
}
by_id = {s['id']: s for s in d}
order = [s['id'] for s in d]
for fname, (doc, ids) in FILES.items():
    used_named.clear()
    body = '\n'.join(section(by_id[i]) for i in ids)
    imports = ['super::*']
    text = '//! `Modules/CalcSections.lua`: %s\n\nuse super::*;\n\n%s' % (doc, body)
    open(OUT + fname + '.rs', 'w', encoding='utf-8', newline='\n').write(text)
allids = [i for f in FILES.values() for i in f[1]]
assert sorted(allids) == sorted(order), (set(order) ^ set(allids))
mods = {i: f for f, (_, ids) in FILES.items() for i in ids}
print('pub static SECTIONS: [Section; %d] = [' % len(order))
for i in order: print('    %s::%s,' % (mods[i], const_name(i)))
print('];')
for name, l in NAMED.items():
    print('const %s: &[&str] = &[%s];' % (name, ', '.join(q(x) for x in l)))
