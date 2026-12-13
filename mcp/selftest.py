"""End-to-end check of the MCP tools without an MCP client.
Does not write anything to the builds folder."""
import json
import sys

sys.path.insert(0, "/app/mcp")
import server as s  # noqa: E402


def show(title, value, limit=400):
    text = json.dumps(value, default=str)
    print(f"[ok] {title}: {text[:limit]}{'...' if len(text) > limit else ''}")


show("new_build", s.new_build("Witch", "Infernalist", 90)["stats"]["Life"])
show("add_skill_group", s.add_skill_group([{"name": "Fireball"}])["statChanges"].get("CombinedDPS"))
show("rank_passives", [n["name"] for n in s.rank_passives(max_cost=4, limit=3)["nodes"]])
show("rank_supports", [g["name"] for g in s.rank_supports(limit=3)["supports"]])
code = s.export_build_code()["buildCode"]
info = s.load_build(code)
show("build code round-trip", {"class": info["class"], "groups": len(info["skillGroups"])})
show("list_saved_builds", f"{len(s.list_saved_builds())} builds visible in /builds")
print("SELFTEST PASSED")
