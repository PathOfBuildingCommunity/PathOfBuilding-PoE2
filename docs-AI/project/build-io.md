# Build Files, Import & Trade

[← Back to index](../README.md)

## Build XML

`Build:SaveDB()` in [`Modules/Build.lua`](../../src/Modules/Build.lua) writes an XML document. Each tab object is a "saver" for its own element:

```xml
<PathOfBuilding2>
  <Build level="90" className="Witch" ascendClassName="Infernalist" targetVersion="0_1" …>
    <PlayerStat stat="Life" value="…"/> …
  </Build>
  <Tree activeSpec="1"><Spec treeVersion="1_0" classId="…" nodes="…"/></Tree>
  <Items activeItemSet="1"> <Item id="1">…item text…</Item> <ItemSet …><Slot name="Weapon 1" itemId="1"/></ItemSet></Items>
  <Skills activeSkillSet="1"> <SkillSet><Skill slot="…"><Gem gemId="…" level="20" quality="0"/></Skill></SkillSet></Skills>
  <Config>…</Config> <Notes>…</Notes> <Calcs>…</Calcs> <Import>…</Import> <Party>…</Party>
</PathOfBuilding2>
```

Item sets, skill sets, config sets and tree specs can be combined into **loadouts** (`BuildSetService`, `*SetService.lua`).

## Build codes

The Import tab's *Generate* produces: `base64url( Deflate( XML ) )`. Import reverses it (`Inflate(base64.decode(…))`). Supported paste sites are listed in [`Modules/BuildSiteTools.lua`](../../src/Modules/BuildSiteTools.lua): **pobb.in**, **poe.ninja** (poe2), **Pastebin** (and a proxy).

## Character import

[`Classes/ImportTab.lua`](../../src/Classes/ImportTab.lua) + [`Classes/PoEAPI.lua`](../../src/Classes/PoEAPI.lua) use the official API (`https://api.pathofexile.com`) with **OAuth** to list characters and download:

- passive tree + jewels → `ImportPassiveTreeAndJewels`
- items + socketed gems/runes → `ImportItemsAndSkills`, `ImportItem`, `ImportSocketedItems`
- quest rewards → `ImportQuestRewardConfig`

The latest commit (`#2769`) added reporting of skills/supports that couldn't be recognised on import.

## Export to the in-game Build Planner

[`Modules/BuildExportPoE2.lua`](../../src/Modules/BuildExportPoE2.lua) serialises one loadout to a `.build` JSON file that PoE2's in-game BuildPlanner can load (uses `dkjson`).

## Trade

`TradeQuery.lua`, `TradeQueryGenerator.lua`, `TradeQueryRequests.lua`, `TradeQueryRateLimiter.lua` build weighted-sum searches on the official trade site: they evaluate how much each stat would improve a chosen output (e.g. Full DPS, EHP) and generate a trade query with those weights. `Data/TradeSiteStats.lua` and `Data/QueryMods.lua` map PoB mods to trade stat IDs. `CompareBuySimilar.lua` builds "buy similar" searches from an equipped item.
