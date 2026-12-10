# pob-calc porting guide

How the Lua calc pipeline (`Modules/Calc*.lua`, `Modules/Calcs.lua`) maps onto Rust, and
the conventions to follow when changing it. Every calc module is ported; the large Lua
functions (`calcs.perform`, `calcs.offence`, `calcs.defence`, `calcs.triggers`) are split
into one Rust module per section, run in the Lua order against a context struct holding
the Lua function's locals.

## Layout

| Lua | Rust |
| --- | --- |
| `Classes/ModStore.lua`, `ModDB.lua`, `ModList.lua` | `mod_store` (`ModStore`, `StoreRef`, `ModCfg`) |
| `Modules/CalcTools.lua` | `calc_tools` (mod helpers, gem/skill helpers, skill instance stats) |
| `Modules/CalcSetup.lua` | `setup` (`init_env`, `init_mod_db`, node and item passes, socket groups, supports, skills) |
| `Modules/CalcActiveSkill.lua` | `active_skill` (`create_active_skill`, `build_active_skill_mod_list`, `create_minion_skills`, `copy_active_skill`, ...) |
| `Modules/CalcPerform.lua` | `perform` (`perform`; actor helpers in `perform/actor`, then buffs, curses, flasks, item requirements, exports, ...) |
| `Modules/CalcOffence.lua` | `offence` (`offence`; setup, conversions, hit, crit, speed, ailments, DoT, DPS combination, costs, ...) |
| `Modules/CalcDefence.lua` | `defence` (resists, primary defences, block, pools, recovery, EHP in `defence/ehp`) |
| `Modules/CalcTriggers.lua` | `triggers` (default trigger handling, trigger sources, meta gem energy) |
| `Modules/Calcs.lua` | `calcs` (`build_output`, `MiscCalculator`, `calc_full_dps`, `build_active_skill`) |
| `Modules/CalcBreakdown.lua` | `breakdown` |
| the env, actors, skills, effects, build input | `model` |

Builds are assembled from a build file by the `pob-engine` crate (`load_build`), which
plays the role of the Lua `build` object (items tab, skills tab, config tab, tree spec).

## Ownership model

The Lua shares tables freely and mutates them through any reference. Rust mirrors that
with interior mutability so the calc functions can keep the Lua shape:

- `Env` is passed as `&Env`; every field that Lua mutates during a pass is a `Cell` or
  `RefCell`. Fields fixed at creation (`build`, `mode`, `mod_db`, `player`, ...) are
  plain.
- Actors are `ActorRef = Rc<Actor>`. Links between actors (`player`, `enemy`, `parent`,
  `partyMembers`) are `Weak` and set with `set_player`/`set_enemy`/`set_parent`; read
  them with `actor.enemy()` etc. The env owns the strong references (`env.player`,
  `env.enemy`, `env.minion`, `skill.minion`).
- Skills are `SkillRef = Rc<ActiveSkill>`; `skill.actor` is a `Weak<Actor>` (use
  `skill.actor()`), `summon_skill` is `Weak` too.
- Skill effects are `EffectRef = Rc<SkillEffect>` because support effects are shared by
  every skill they support and their `superseded` flag is updated in place.
  `env.support_effects` keeps them alive; gems hold `Weak` display/support effects.
- Socket groups and gems from the skills tab are `GroupRef = Rc<RefCell<SocketGroup>>`
  and `GemRef = Rc<RefCell<GemInstance>>`. Lua tables keyed by group use the group's
  pointer (`GroupKey`).
- Mod stores are `StoreRef = Rc<ModStore>` (a ModDB or ModList, see `StoreKind`); every
  store method takes `&self`. A store points back at its actor through
  `ActorEnv` (implemented by `Actor`), which is how `ActorCondition`/`PerStat` tags
  reach other actors.

## Lua tables to Rust types

Fixed-shape tables become typed structs; tables whose keys come from data or user input
stay string-keyed.

| Lua | Rust |
| --- | --- |
| `env` | `model::Env` |
| `actor` (`env.player`, `env.enemy`, `env.minion`) | `model::Actor` |
| `activeSkill` | `model::ActiveSkill` |
| `activeEffect`, support effects | `model::SkillEffect` |
| `activeEffect.statSet` / `statSetCalcs` | `StatSetSel` (`effect.stat_set_for(calcs)`) |
| `skillFlags` | `SkillFlags` (set of true flags), shared as `SkillFlagsRef` |
| `skillTypes` | `SkillTypes` (set of `SkillType`) |
| `skillCfg`, `weapon1Cfg`, `weapon2Cfg` | `ModCfg` |
| `skillCfg.skillCond` | `SkillCond` (own entries plus fallbacks, like the Lua metatable) |
| `skillData`, `weaponData1/2`, `env.configInput`, jewel data | `pob_core::Table` (`TableExt` for `num`/`flag`/`opt_num`) |
| `modDB.conditions`, `modDB.multipliers` | `RefCell<HashMap<..>>` on `ModStore` (`condition`, `set_condition`, `multiplier`, `set_multiplier`) |
| `actor.output` | `Output` (`OutputRef`), with nested `child`/`ensure_child` tables |
| `actor.breakdown` | `Breakdown` (`BreakdownRef`) |
| `item` | `CalcItem` (`ItemRef`), a snapshot of a `pob-items` item |
| ad hoc fields a later module adds | `extra: RefCell<Table>` on `Env`, `Actor`, `ActiveSkill` |

`extra` is the escape hatch for one-off fields; give a field a real member once more
than one module uses it.

Some mod values are strings in Lua because the parser passes a pattern capture straight
through (`"50"`), and Lua arithmetic coerces them. Where the Lua does arithmetic on a mod
value or tag field, read it with `Value::arith_num`, not `as_num`: `ModStore::sum`,
`ModStore::more` and `PercentStat` already do.

## Reading and writing skill state

```rust
// skillData
let radius = skill.data_num("radius");            // Option<f64>, nil-aware
skill.set_data("damageEffectiveness", 1.5);
// skillFlags (statSetCalcs when `calcs`)
if skill.has_flag(calcs, "attack") { .. }
skill.skill_flags_ref(calcs).borrow_mut().set("hit", true);
// skillTypes
if skill.has_type(SkillType::Spell) { .. }
// skillCfg / skillModList
let cfg = skill.skill_cfg();
let inc = skill.skill_mod_list().sum(ModType::Inc, Some(&cfg), &["Damage"]);
cfg.skill_cond.set("Empowered", true);
// conditions and multipliers
actor.mod_db().set_condition("Moving", true);
let rage = actor.mod_db().multiplier("Rage");
```

Lua distinguishes `nil` from `0`: use `opt_num`/`data_num` (returning `Option`) where it
does, and `num` (`or 0`) only where the Lua writes `or 0`.

## Output and breakdowns

`actor.output()` returns the shared `OutputRef`. `Output::set` with `Nil` removes the
key; `add` is `output[k] = (output[k] or 0) + d`. Nested tables (`output.MainHand`,
`output.Minion`) are children, shared by reference like the Lua.

Breakdowns exist only when `env.build_breakdown` is set; check it before building lines
(as the Lua checks `breakdown`). `Breakdown::set_lines`, `slot`, `simple`, `leech` and
the free functions `multi_chain`, `mod_breakdown`, `area`, `eff_mult`, `dot`, `crit_dot`
match the `CalcBreakdown.lua` helpers of the same names; `breakdown::fmt` is
`string.format`.

## Conventions for porting a Lua function

- One Rust function per Lua function, named in snake_case, with a doc line naming the
  Lua function when the name differs. Keep the Lua statement order; parity tests depend
  on mod insertion order where `Override`/`List` mods are read.
- Take `env: &Env` first, then the actor/skill (`&ActorRef`, `&SkillRef`), then the rest.
- Replace hash iteration with a deterministic order (`BTreeMap`, sorted vectors). Where
  the Lua result depends on `pairs()` order, note it next to the code and compare it as
  a set in the parity test.
- Keep Lua quirks and bugs as they are, with a short comment saying what the Lua does;
  parity is the goal. Fixes belong in the Lua first.
- Lua recursion that restarts a pass (`calcs.initEnv` calling itself) returns a value
  telling the caller to restart (`populate` returns `Option<Override>`).
- Numbers formatted into strings (mod sources, labels) go through
  `pob_core::lua_fmt::num_to_string` so they print like Lua's `tostring`.
- Read game data through `pob_data::global()`; data from `Modules/Data.lua` literals is in
  `constants` and keyed by string. The JSON dump stores a contiguous `1..n` numeric key
  range as the table's sequence part, so look those keys up in `Table::seq`.
- Verify against the Lua with an oracle test (`pob-oracle`): generate the build in the
  Lua UI, dump the Lua state as JSON, and diff it against the Rust model. See
  `crates/pob-engine/tests/init_env_parity.rs`, `perform_parity.rs` and
  `offence_parity.rs`.
- The busted specs in `spec/System` run against the Rust calculations through
  `crates/pob-engine/tests/spec_harness` (one `tests/spec_<name>.rs` per spec file): the
  spec sets its build up in the Lua UI, and its reads of the calculation results return
  the Rust values, each also compared with the Lua value. A field the harness doesn't
  expose fails the case; add it to `spec_harness/objects.rs`.
