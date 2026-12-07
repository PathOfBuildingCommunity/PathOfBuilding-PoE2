"""Refresh the generator's local PoE2DB engraving tiers and support names."""
from html import unescape
from pathlib import Path
import subprocess
import json
import re

DATA = Path(__file__).resolve().parents[1] / "src" / "Data"
BASE = "https://poe2db.tw/us/"


def page(name):
    return subprocess.check_output(["curl", "--fail", "--silent", "--show-error", "--location",
                                    "--max-time", "30", BASE + name], text=True)


def engraving_table(document):
    grid = next(part.split("</table>")[0] for part in document.split("<table")
                if ">Weapon</th><th>Tier</th><th>Gems</th>" in part)
    tiers = {}
    for row in grid.split("<tr>"):
        tier = re.search(r"</a></td><td>(\d+)</td>", row)
        if tier:
            for name in re.findall(r'<figcaption[^>]*><a[^>]*href="/us/[^"]+"[^>]*>([^<]+)</a>', row):
                tiers[unescape(name)] = int(tier[1])
    if not tiers:
        raise ValueError("Empty gemcutting table")
    return tiers


def write_table(filename, header, rows):
    entries = [f"\t[{json.dumps(name)}] = {value},\n" for name, value in sorted(rows.items())]
    (DATA / filename).write_text(header + "return {\n" + "".join(entries) + "}\n", encoding="utf-8")


if __name__ == "__main__":
    tiers = engraving_table(page("Skill_Gems"))
    tiers.update(engraving_table(page("Spirit_Gems")))
    local = set(re.findall(r'\n\s*name = "([^"]+)",', (DATA / "Gems.lua").read_text(encoding="utf-8")))
    supports = {}
    for row in page("Support_Gems").split("<tr data-filters=")[1:]:
        link = re.search(r'<td><a[^>]+href="/us/[^"]+"[^>]*>([^<>]+)</a>', row.split("<tr")[0])
        if link and unescape(link[1]) in local:
            supports[unescape(link[1])] = "true"
    if not supports:
        raise ValueError("Empty support catalogue")
    write_table("BuildGeneratorGems.lua", "-- Engravable gems in the PoE2DB Skill Gems and Spirit Gems tier tables.\n"
                "-- https://poe2db.tw/us/Skill_Gems and https://poe2db.tw/us/Spirit_Gems\n"
                "-- Values are the minimum uncut gem tier.\n", tiers)
    write_table("BuildGeneratorSupports.lua", "-- Support names listed by PoE2DB, intersected with the installed gem data.\n"
                "-- https://poe2db.tw/us/Support_Gems\n", supports)
    print(f"{len(tiers)} engravable gems, {len(supports)} local supports")
