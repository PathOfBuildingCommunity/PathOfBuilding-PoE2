# Uniques

[← Back to index](../README.md)


Uniques are stored as raw item text blocks (`[[ ... ]]`) in `src/Data/Uniques/<category>.lua`, exactly as they appear when copied in-game, plus PoB directives (`Variant:`, `{variant:1,2}`, `Source:`, `League:`, `Implicits:`). `Item:ParseRaw()` turns them into item objects at startup.

Special files in `src/Data/Uniques/Special/`: `Generated.lua` (uniques built in code because they have too many variants, e.g. Time-Lost jewels), `New.lua` (placeholder for announced uniques), `race.lua` (race rewards).

## Count by category

| Category | Uniques |
|---|---|
| [Body Armours](../equipment/armour/body.md) | 72 |
| [Helmets](../equipment/armour/helmet.md) | 53 |
| [Rings](../equipment/jewellery/ring.md) | 38 |
| [Gloves](../equipment/armour/gloves.md) | 37 |
| [Shields](../equipment/armour/shield.md) | 30 |
| [Amulets](../equipment/jewellery/amulet.md) | 26 |
| [Boots](../equipment/armour/boots.md) | 25 |
| [Maces](../equipment/weapons/mace.md) | 24 |
| [Belts](../equipment/jewellery/belt.md) | 21 |
| [Flasks & Charms](../equipment/other/flask.md) | 18 |
| [Staves & Quarterstaves](../equipment/weapons/staff.md) | 17 |
| [Bows](../equipment/weapons/bow.md) | 11 |
| [Spears](../equipment/weapons/spear.md) | 10 |
| [Jewels](../equipment/other/jewel.md) | 9 |
| [Sceptres](../equipment/weapons/sceptre.md) | 9 |
| [Foci](../equipment/armour/focus.md) | 8 |
| [Quivers](../equipment/armour/quiver.md) | 8 |
| [Wands](../equipment/weapons/wand.md) | 8 |
| [Talismans](../equipment/weapons/talisman.md) | 6 |
| [Crossbows](../equipment/weapons/crossbow.md) | 5 |
| [Axes](../equipment/weapons/axe.md) | 0 |
| [Claws](../equipment/weapons/claw.md) | 0 |
| [Prospero's Coin](../equipment/other/coin.md) | 0 |
| [Daggers](../equipment/weapons/dagger.md) | 0 |
| [Fishing Rods](../equipment/weapons/fishing.md) | 0 |
| [Flails](../equipment/weapons/flail.md) | 0 |
| [Transcendent Limbs](../equipment/other/incursionlimb.md) | 0 |
| soulcore | 0 |
| [Swords](../equipment/weapons/sword.md) | 0 |
| tincture | 0 |
| [Trap Tools](../equipment/weapons/traptool.md) | 0 |

**Total: 435.** Swords, daggers, axes, claws and flails currently have **no** uniques in the data.

## All uniques

| Unique | Base | Category | Source |
|---|---|---|---|
| Ab Aeterno | Grand Cuisses | boots | Drops from Arbiter of Ash in The Burning Monolith |
| Adonia's Ego | Siphoning Wand | wand | — |
| Aerisvane's Wings | Burnished Gauntlets | gloves | — |
| Alkem Eira | Blazon Crest Shield | shield | — |
| Alpha's Howl | Plumed Cap | helmet | — |
| Amor Mandragora | Changeling Talisman | talisman | — |
| Andvarius | Gold Ring | ring | — |
| Apep's Supremacy | Voodoo Focus | focus | — |
| Apron of Emiran | Hermit Garb | body | — |
| Arakaali's Gift | Antidote Charm | flask | — |
| Arvil's Wheel | Hardwood Targe | shield | — |
| Ashrend | Pathfinder Coat | body | — |
| Asphyxia's Wrath | Broadhead Quiver | quiver | — |
| Assailum | Closed Helm | helmet | Drops from Kosis, The Revelation |
| Astramentis | Stellar Amulet | amulet | — |
| Atsak's Sight | Veiled Mask | helmet | — |
| Atziri's Acuity | Moulded Mitts | gloves | — |
| Atziri's Contempt | Pronged Spear | spear | Drops from Atziri's Vault in Vaal Temple |
| Atziri's Disdain | Gold Circlet | helmet | — |
| Atziri's Rule | Reflecting Staff | staff | Drops from Atziri's Vault in Vaal Temple |
| Atziri's Splendour | Sacrificial Regalia | body | Drops from Atziri's Vault in Vaal Temple |
| Atziri's Step | Cinched Boots | boots | Drops from Atziri's Vault in Vaal Temple |
| Aurseize | Layered Gauntlets | gloves | — |
| Beacon of Azis | Solar Amulet | amulet | — |
| Beetlebite | Velour Shoes | boots | Drops from The King in the Mists in Crux of Nothingness |
| Beira's Anguish | Dousing Charm | flask | — |
| Belly of the Beast | Explorer Armour | body | — |
| Berek's Grip | Two-Stone Ring | ring | — |
| Berek's Pass | Two-Stone Ring | ring | — |
| Berek's Respite | Two-Stone Ring | ring | — |
| Beyond Reach | Visceral Quiver | quiver | Drops from Xesht, We That Are One in Twisted Domain |
| Bijouborne | Double Belt | belt | — |
| Birth of Fury | Stone Greaves | boots | — |
| Birthright Buckle | Wide Belt | belt | — |
| Bitterbloom | Feathered Robe | body | — |
| Black Sun Crest | Wrapped Greathelm | helmet | — |
| Blackbraid | Fur Plate | body | — |
| Blackflame | Amethyst Ring | ring | — |
| Blackgleam | Fire Quiver | quiver | — |
| Blackheart | Iron Ring | ring | — |
| Blessed Bonds | Linen Wraps | gloves | No longer obtainable |
| Blistering Bond | Ruby Ring | ring | — |
| Blood Price | Fierce Greathelm | helmet | — |
| Blood of the Warrior | Gargantuan Life Flask | flask | — |
| Bloodbarrier | Iron Buckler | shield | — |
| Blueflame Bracers | Goldcast Cuffs | gloves | — |
| Bones of Ullr | Lattice Sandals | boots | — |
| Brain Rattler | Studded Greatclub | mace | — |
| Bramblejack | Rusted Cuirass | body | — |
| Breath of the Mountains | Sapphire Charm | flask | — |
| Briarpatch | Laced Boots | boots | — |
| Briskwrap | Rhoahide Coat | body | — |
| Bristleboar | Leather Vest | body | — |
| Bronzebeard | Horned Crown | helmet | — |
| Brutus' Lead Sprinkler | Morning Star | mace | — |
| Brynhand's Mark | Wooden Club | mace | — |
| Bursting Decay | Unset Ring | ring | — |
| Bushwhack | Lizardscale Boots | boots | — |
| Byrnabas | Wide Belt | belt | — |
| Cadiro's Gambit | Primed Quiver | quiver | — |
| Calgyra's Arc | Ornate Buckler | shield | — |
| Call of the Brotherhood | Topaz Ring | ring | — |
| Candlemaker | Sombre Gloves | gloves | — |
| Carnage Heart | Amber Amulet | amulet | — |
| Carrion Call | Engraved Focus | focus | — |
| Cat O' Nine Tails | Utility Belt | belt | — |
| Chainsting | Hunting Spear | spear | — |
| Chernobog's Pillar | Blacksteel Tower Shield | shield | — |
| Chober Chaber | Leaden Greathammer | mace | — |
| Choir of the Storm | Jade Amulet | amulet | Drops from Xesht, We That Are One in Twisted Domain |
| Cloak of Defiance | Havoc Raiment | body | — |
| Cloak of Flame | Silk Robe | body | — |
| Coat of Red | Chain Mail | body | — |
| Collapsing Horizon | Aeonic Quarterstaff | staff | Drops from Kosis, The Revelation |
| Constricting Command | Viper Cap | helmet | — |
| Controlled Metamorphosis | Diamond | jewel | Drops from Xesht, We That Are One in Twisted Domain |
| Cornathaum | Heavy Crown | helmet | — |
| Corona of the Red Sun | Warrior Greathelm | helmet | — |
| Corpsewade | Iron Greaves | boots | — |
| Cospri's Will | Assassin Garb | body | — |
| Couture of Crimson | Gilded Vestments | body | — |
| Coward's Legacy | Mail Belt | belt | — |
| Cracklecreep | Ruby Ring | ring | — |
| Crest of Ardura | Jingling Crest Shield | shield | — |
| Crown of Eyes | Vermeil Circlet | helmet | — |
| Crown of Thorns | Twig Circlet | helmet | — |
| Crown of the Pale King | Cultist Crown | helmet | — |
| Crown of the Victor | Iron Crown | helmet | — |
| Cursecarver | Acrid Wand | wand | — |
| Daevata's Wind | War Spear | spear | — |
| Darkness Enthroned | Fine Belt | belt | — |
| Darkray Vectors | Braced Sabatons | boots | — |
| Death Articulated | Ornate Gauntlets | gloves | — |
| Death Rush | Emerald Ring | ring | — |
| Death's Harp | Dualstring Bow | bow | — |
| Deathblow | Doubled Gauntlets | gloves | — |
| Deathrattle | Twig Focus | focus | — |
| Decree of Acuity | Ancient Visor | helmet | — |
| Decree of Flight | Ancient Leggings | boots | — |
| Decree of Loyalty | Ancient Mail | body | — |
| Defiance of Destiny | Jade Amulet | amulet | — |
| Deidbell | Elite Greathelm | helmet | — |
| Demon Stitcher | Intricate Gloves | gloves | — |
| Dionadair | Splintered Tower Shield | shield | — |
| Doedre's Damning | Lazuli Ring | ring | — |
| Doedre's Tenure | Stitched Gloves | gloves | — |
| Doomfletch | Composite Bow | bow | — |
| Doomgate | Braced Tower Shield | shield | — |
| Doryani's Prototype | Scale Mail | body | — |
| Double Vision | Dyad Crossbow | crossbow | — |
| Dreadfist | Bolstered Mitts | gloves | — |
| Dream Fragments | Sapphire Ring | ring | — |
| Drillneck | Penetrating Quiver | quiver | Drops from Atziri's Vault in Vaal Temple |
| Duality | Warding Quarterstaff | staff | — |
| Dunkelhalt | Leather Buckler | shield | — |
| Dusk Vigil | Ashen Staff | staff | — |
| Dustbloom | Studded Vest | body | — |
| Earthbound | Voltaic Staff | staff | — |
| Edyrn's Tusks | Iron Cuirass | body | — |
| Effigy of Cruelty | Antler Focus | focus | — |
| Elevore | Hunter Hood | helmet | — |
| Empire's Grasp | Titan Mitts | gloves | — |
| Enezun's Charge | Volatile Wand | wand | — |
| Enfolding Dawn | Pilgrim Vestments | body | — |
| Erian's Cobble | Guarded Helm | helmet | — |
| Eshtera's Path | Ring | ring | Drops from Zarokh, the Temporal |
| Essentia Sanguis | Furtive Wraps | gloves | — |
| Eventide Petals | Veridical Chain | amulet | — |
| Evergrasping Ring | Pearl Ring | ring | — |
| Eye of Chayula | Gold Amulet | amulet | — |
| Eyes of the Runefather | Venerable Defender | shield | — |
| Ezomyte Peak | Soldier Greathelm | helmet | — |
| Facebreaker | Stocky Mitts | gloves | — |
| Fairgraves' Curse | Artillery Bow | bow | — |
| Feathered Fortress | Crescent Targe | shield | — |
| Fireflower | Solar Amulet | amulet | — |
| Fixation of Yix | Stellar Amulet | amulet | — |
| Font of Power | Omen Sceptre | sceptre | — |
| For Utopia | Stone Charm | flask | — |
| Forbidden Gaze | Chain Tiara | helmet | No longer obtainable |
| Forgotten Warden | Primal Markings | body | — |
| Forsaken Bangle | Amethyst Charm | flask | — |
| Foxshade | Quilted Vest | body | — |
| Frostbreath | Slim Mace | mace | — |
| Fury of the King | Ashbark Talisman | talisman | — |
| Gamblesprint | Embossed Boots | boots | — |
| Geofri's Sanctuary | Revered Vestments | body | — |
| Ghostmarch | Threaded Shoes | boots | — |
| Ghostwrithe | Tattered Robe | body | — |
| Gifts from Above | Prismatic Ring | ring | — |
| Glimpse of Chaos | Tribal Mask | helmet | Drops from Trialmaster in The Trial of Chaos |
| Gloamgown | Elementalist Robe | body | — |
| Gloomform | Waxed Jacket | body | — |
| Glowswarm | Lazuli Ring | ring | — |
| Goldrim | Felt Cap | helmet | — |
| Goregirdle | Plate Belt | belt | — |
| Grand Spectrum | Emerald | jewel | — |
| Grand Spectrum | Ruby | jewel | — |
| Grand Spectrum | Sapphire | jewel | — |
| Gravebind | Rope Cuffs | gloves | — |
| Greed's Embrace | Vaal Cuirass | body | — |
| Greymake | Brimmed Helm | helmet | — |
| Grip of Winter | Firm Bracers | gloves | — |
| Guiding Palm | Shrine Sceptre | sceptre | — |
| Guiding Palm of the Eye | Shrine Sceptre | sceptre | — |
| Guiding Palm of the Heart | Shrine Sceptre | sceptre | — |
| Guiding Palm of the Mind | Shrine Sceptre | sceptre | — |
| Hand of Wisdom and Action | Variant: Pre 0.2.0 | gloves | Drops from Xesht, We That Are One in Twisted Domain |
| Hateforge | Moulded Mitts | gloves | Drops from Trialmaster in The Trial of Chaos |
| Headhunter | Heavy Belt | belt | — |
| Heartbound Loop | Pearl Ring | ring | — |
| Heatshiver | Velvet Cap | helmet | — |
| Heroic Tragedy | Timeless Jewel | jewel | Drops from Olroth, Origin of the Fall |
| Hinekora's Sight | Stellar Amulet | amulet | — |
| Hoghunt | Felled Greatclub | mace | — |
| Horns of Bynden | Rusted Greathelm | helmet | — |
| Horror's Flight | Engraved Bracers | gloves | — |
| Hrimnor's Hymn | Oak Greathammer | mace | — |
| Hyrri's Ire | Adorned Coat | body | — |
| Hysseg's Claw | Familial Talisman | talisman | — |
| Icefang Orbit | Iron Ring | ring | — |
| Icetomb | Mail Vestments | body | — |
| Idle Hands | Sectioned Bracers | gloves | — |
| Idol of Uldurn | Crimson Amulet | amulet | — |
| Igniferis | Crimson Amulet | amulet | — |
| Immaculate Adherence | Solar Amulet | amulet | — |
| Indigon | Magus Tiara | helmet | — |
| Infernoclasp | Plate Belt | belt | No longer obtainable |
| Ingenuity | Utility Belt | belt | Drops from The King in the Mists in Crux of Nothingness |
| Innsmouth | Shabby Hood | helmet | — |
| Ironbound | Warden Bow | bow | — |
| Irongrasp | Vagabond Armour | body | — |
| Ironride | Visored Helm | helmet | — |
| Jarngreipr | Ringmail Gauntlets | gloves | — |
| Kalandra's Touch | Ring | ring | — |
| Kaltenhalt | Ridged Buckler | shield | — |
| Kaom's Heart | Conqueror Plate | body | — |
| Keelhaul | Linen Belt | belt | — |
| Keeper of the Arc | Spiritbone Crown | helmet | Drops from Olroth, Origin of the Fall |
| Killjoy | Linen Wraps | gloves | — |
| Kingsguard | Full Plate | body | — |
| Kitoko's Current | Jewelled Gloves | gloves | — |
| Lavianga's Spirits | Gargantuan Mana Flask | flask | — |
| Leer Cast | Hooded Mask | helmet | — |
| Legionstride | Rough Greaves | boots | — |
| Leopold's Applause | Embroidered Gloves | gloves | — |
| Levinstone | Topaz Ring | ring | — |
| Lifesprig | Attuned Wand | wand | — |
| Lightning Coil | Ancestral Mail | body | — |
| Ligurium Talisman | Lapis Amulet | amulet | — |
| Liminal Coil | Twisted Wand | wand | — |
| Lioneye's Glare | Heavy Bow | bow | — |
| Lochtonial Caress | Tempered Mitts | gloves | — |
| Luminous Pace | Straw Sandals | boots | — |
| Lycosidae | Rampart Tower Shield | shield | — |
| Mageblood | Utility Belt | belt | — |
| Mahuxotl's Machination | Omen Crest Shield | shield | Drops from Trialmaster in The Trial of Chaos |
| Maligaro's Virtuosity | Fine Bracers | gloves | — |
| Marohi Erqi | Totemic Greatclub | mace | — |
| Mask of the Sanguimancer | Face Mask | helmet | — |
| Mask of the Stitched Demon | Feathered Tiara | helmet | — |
| Matsya | Crescent Quarterstaff | staff | — |
| Meginord's Girdle | Rawhide Belt | belt | — |
| Melting Maelstrom | Ultimate Mana Flask | flask | Drops from Kosis, The Revelation |
| Merit of Service | Pelage Targe | shield | No longer obtainable |
| Midnight Braid | Rawhide Belt | belt | — |
| Mind of the Council | Death Mask | helmet | — |
| Ming's Heart | Amethyst Ring | ring | — |
| Mist Whisper | Makeshift Crossbow | crossbow | — |
| Mjölner | Torment Club | mace | — |
| Morior Invictus | Grand Regalia | body | Drops from Arbiter of Ash in The Burning Monolith |
| Murkshaft | Toxic Quiver | quiver | — |
| Myris Uxor | Covert Hood | helmet | — |
| Nascent Hope | Thawing Charm | flask | — |
| Nazir's Judgement | Steelpoint Quarterstaff | staff | — |
| Nebuloch | Brigand Mace | mace | — |
| Necromantle | Bone Raiment | body | — |
| Ngamahu's Chosen | Ruby Charm | flask | — |
| Nightfall | Fortress Tower Shield | shield | — |
| Nightscale | Pauascale Gloves | gloves | — |
| Nocturne | Wooden Buckler | shield | — |
| Northpaw | Suede Bracers | gloves | — |
| Oaksworn | Variant: Pre 0.2.0 | shield | — |
| Obern's Bastion | Stacked Sabatons | boots | — |
| Olroth's Resolve | Ultimate Life Flask | flask | Drops from Olroth, Origin of the Fall |
| Olrovasara | Torment Club | mace | Drops from Olroth, Origin of the Fall |
| Opportunity | Ultimate Life Flask | flask | — |
| Original Sin | Amethyst Ring | ring | — |
| Painter's Servant | Torn Gloves | gloves | — |
| Palm of the Dreamer | Shrine Sceptre | sceptre | — |
| Pariah's Embrace | Cloaked Mail | body | — |
| Perandus Seal | Gold Ring | ring | — |
| Perfidy | Knight Armour | body | Drops from Kosis, The Revelation |
| Periphery | Heartwood Shortbow | bow | — |
| Pillar of the Caged God | Variant: Pre 0.2.0 | staff | — |
| Plaguefinger | Gauze Wraps | gloves | — |
| Polcirkeln | Sapphire Ring | ring | — |
| Powertread | Hunting Shoes | boots | — |
| Pragmatism | Explorer Armour | body | Drops from The King in the Mists in Crux of Nothingness |
| Prayers for Rain | Keth Raiment | body | — |
| Prism Guardian | Sectarian Crest Shield | shield | — |
| Prized Pain | Iron Ring | ring | — |
| Quatl's Molt | Serpentscale Coat | body | — |
| Quecholli | Crumbling Maul | mace | — |
| Queen of the Forest | Smuggler Coat | body | — |
| Quill Rain | Shortbow | bow | — |
| Radiant Grief | Lace Hood | helmet | — |
| Rampart Raptor | Tense Crossbow | crossbow | — |
| Rathpith Globe | Sacred Focus | focus | — |
| Rearguard | Blunt Quiver | quiver | — |
| Redblade Banner | Heraldric Tower Shield | shield | — |
| Redemption | Trarthan Cannon | crossbow | — |
| Redflare Conduit | Anchorite Garb | body | — |
| Revered Resin | Amber Amulet | amulet | — |
| Reverie | Shaman Mantle | body | — |
| Rise of the Phoenix | Omen Crest Shield | shield | — |
| Rite of Passage | Golden Charm | flask | — |
| Rondel de Ezo | Plated Buckler | shield | — |
| Rondel of Fragility | Lunar Amulet | amulet | — |
| Runeseeker's Call | Runic Fork | wand | — |
| Ryslatha's Coil | Ornate Belt | belt | — |
| Sacred Flame | Shrine Sceptre | sceptre | Drops from Arbiter of Ash in The Burning Monolith |
| Sacrosanctum | Corvus Mantle | body | — |
| Sadist's Mercy | Flanged Mace | mace | — |
| Saffell's Frame | Emblem Crest Shield | shield | — |
| Safrin's Resolve | Ring | ring | Drops from Zarokh, the Temporal |
| Saitha's Spear | Barbed Spear | spear | — |
| Sands of Silk | Shrouded Vest | body | — |
| Sandstorm Visage | Chain Tiara | helmet | Drops from Zarokh, the Temporal |
| Sanguine Diviner | Bone Wand | wand | — |
| Sanguis Heroum | Staunching Charm | flask | — |
| Scold's Bridle | Jade Tiara | helmet | — |
| Sculpted Suffering | Warpick | mace | — |
| Seed of Cataclysm | Lazuli Ring | ring | — |
| Seeing Stars | {variant:1,2}Plated Mace | mace | — |
| Serle's Grit | Kalguuran Forgehammer | mace | — |
| Serpent's Egg | Gold Amulet | amulet | — |
| Serpent's Lesson | Tonal Focus | focus | — |
| Shackles of the Wretched | Aged Cuffs | gloves | — |
| Shankgonne | Covered Sabatons | boots | — |
| Shavronne's Satchel | Fine Belt | belt | — |
| Shyaba | Temple Maul | mace | — |
| Sierran Inheritance | Marabout Garb | body | — |
| Silks of Veneration | Enlightened Robe | body | — |
| Silverthorne | Spiked Buckler | shield | — |
| Sine Aequo | Grand Manchettes | gloves | Drops from Arbiter of Ash in The Burning Monolith |
| Sire of Shards | Chiming Staff | staff | — |
| Skin of the Loyal | Garment | body | Drops from Xesht, We That Are One in Twisted Domain |
| Skysliver | Winged Spear | spear | — |
| Slivertongue | Zealot Bow | bow | — |
| Snakebite | Spined Bracers | gloves | — |
| Snakepit | Pearl Ring | ring | — |
| Solus Ipse | Grand Visage | helmet | Drops from Arbiter of Ash in The Burning Monolith |
| Soul Mantle | Sacrificial Mantle | body | — |
| Soul Tether | Long Belt | belt | — |
| Spire of Ire | Helix Spear | spear | — |
| Spiteful Floret | Nettle Talisman | talisman | — |
| Splinter of Lorrata | Hardwood Spear | spear | — |
| Splinterheart | Recurve Bow | bow | — |
| Split Personality | Ruby | jewel | — |
| Starkonja's Head | Leatherbound Hood | helmet | — |
| Stone of Lazhwar | Lapis Amulet | amulet | — |
| Strugglescream | Stellar Amulet | amulet | — |
| Sunsplinter | Array Buckler | shield | — |
| Surefooted Sigil | Jade Amulet | amulet | — |
| Surge of the Tide | Lumbering Talisman | talisman | — |
| Svalinn | Crucible Tower Shield | shield | Drops from Olroth, Origin of the Fall |
| Sylvan's Effigy | Stoic Sceptre | sceptre | — |
| Tabula Rasa | Garment | body | — |
| Tangletongue | Forked Spear | spear | — |
| Taryn's Shiver | Gelid Staff | staff | — |
| Temporalis | Silk Robe | body | Drops from Zarokh, the Temporal |
| Tetzlapokal's Desire | Votive Raiment | body | — |
| The Adorned | Diamond | jewel | Drops from Trialmaster in The Trial of Chaos |
| The Anvil | Bloodstone Amulet | amulet | — |
| The Auspex | Exquisite Vest | body | — |
| The Barrow Dweller | Rogue Armour | body | — |
| The Black Cat | Grounding Charm | flask | — |
| The Black Doubt | Hexer's Robe | body | — |
| The Black Insignia | Corsair Cap | helmet | — |
| The Blood Thorn | Wrapped Quarterstaff | staff | — |
| The Brass Dome | Champion Cuirass | body | — |
| The Bringer of Rain | Decorated Helm | helmet | — |
| The Burden of Shadows | Chiming Staff | staff | Drops from The King in the Mists in Crux of Nothingness |
| The Burrower | Topaz Ring | ring | — |
| The Coming Calamity | Heroic Armour | body | — |
| The Covenant | Altar Robe | body | — |
| The Dancing Mirage | Wayfarer Jacket | body | — |
| The Dark Defiler | Rattling Sceptre | sceptre | — |
| The Deepest Tower | Spiritbone Crown | helmet | No longer obtainable |
| The Devouring Diadem | Wicker Tiara | helmet | — |
| The Empty Roar | Cultist Greathammer | mace | — |
| The Eternal Spark | Crystal Focus | focus | — |
| The Everlasting Gaze | Azure Amulet | amulet | — |
| The Fall of the Axe | Silver Charm | flask | — |
| The Fallen Formation | Lamellar Mail | body | No longer obtainable |
| The Flesh Poppet | Vicious Talisman | talisman | — |
| The Gnashing Sash | Wide Belt | belt | — |
| The Hammer of Faith | Giant Maul | mace | — |
| The Hollow Mask | Hewn Mask | helmet | — |
| The Infinite Pursuit | Bronze Greaves | boots | — |
| The Knight-errant | Mail Sabatons | boots | — |
| The Last Lament | Desolate Crossbow | crossbow | — |
| The Lethal Draw | Sacral Quiver | quiver | — |
| The Mutable Star | Cleric Vestments | body | — |
| The Ordained | Grand Spear | spear | — |
| The Pandemonius | Lapis Amulet | amulet | Drops from Xesht, We That Are One in Twisted Domain |
| The Prisoner's Manacles | Kalguuran Cuffs | gloves | — |
| The Rat Cage | Scout's Vest | body | — |
| The Raven's Flock | Perching Staff | staff | — |
| The Road Warrior | Raider Plate | body | No longer obtainable |
| The Searing Touch | Pyrophyte Staff | staff | — |
| The Sentry | Gothic Quarterstaff | staff | — |
| The Smiling Knight | Cowled Helm | helmet | — |
| The Sunken Vessel | Knight Armour | body | — |
| The Surrender | {variant:1}Stone Tower Shield | shield | — |
| The Taming | Prismatic Ring | ring | — |
| The Three Dragons | Solid Mask | helmet | — |
| The Unborn Lich | Ravenous Staff | staff | — |
| The Unleashed | Revered Vestments | body | — |
| The Vertex | Tribal Mask | helmet | — |
| The Vile Knight | Shielded Helm | helmet | — |
| The Wailing Wall | Effigial Tower Shield | shield | No longer obtainable |
| The Whispering Ice | Permafrost Staff | staff | — |
| The Wicked Quill | Withered Wand | wand | — |
| Thief's Torment | Emerald Ring | ring | — |
| Threaded Light | Woven Focus | focus | — |
| Thrillsteel | Spired Greathelm | helmet | — |
| Thunderfist | Utility Wraps | gloves | — |
| Thunderstep | Studded Boots | boots | No longer obtainable |
| Tidebreaker | Pointed Maul | mace | — |
| Titanrot Cataphract | Maraketh Cuirass | body | — |
| Trampletoe | Trimmed Greaves | boots | — |
| Treefingers | Riveted Mitts | gloves | — |
| Trenchtimbre | Spiked Club | mace | — |
| Trephina | Forge Maul | mace | — |
| Twisted Empyrean | Aberrant Sledge | mace | — |
| Tyranny's Grip | Ironhead Spear | spear | — |
| Uhtred's Chalice | Transcendent Mana Flask | flask | — |
| Umbilicus Immortalis | Linen Belt | belt | — |
| Undying Hate | Timeless Jewel | jewel | Drops from Vessel of Kulemak |
| Ungil's Harmony | Azure Amulet | amulet | — |
| Valako's Roar | Topaz Charm | flask | — |
| Valako's Vice | Plate Gauntlets | gloves | — |
| Veil of the Night | Martyr Crown | helmet | — |
| Veilpiercer | Amethyst Ring | ring | — |
| Venopuncture | Iron Ring | ring | — |
| Ventor's Gamble | Gold Ring | ring | — |
| Vestige of Darkness | Tenebrous Crown | helmet | — |
| Vigilant View | Emerald Ring | ring | — |
| Vis Mortis | Scholar's Raiment | body | — |
| Visage of Ayah | Beaded Circlet | helmet | — |
| Voices | Sapphire | jewel | — |
| Voll's Protector | {variant:1}Ironclad Vestments | body | — |
| Voltaxic Rift | Fanatic Bow | bow | — |
| Waistgate | Heavy Belt | belt | — |
| Wake of Destruction | Secured Leggings | boots | — |
| Wandering Reliquary | Steel Plate | body | — |
| Wanderlust | Wrapped Sandals | boots | — |
| Waveshaper | Tideseer Mantle | body | — |
| Whisper of the Brotherhood | Sapphire Ring | ring | — |
| Widow's Reign | Knight Armour | body | — |
| Widowhail | Crude Bow | bow | — |
| Window to Paradise | Barricade Tower Shield | shield | — |
| Windscream | Feathered Sandals | boots | — |
| Wings of Caelyn | Rusted Greathelm | helmet | — |
| Wondertrap | Silk Slippers | boots | — |
| Wulfsbane | Painted Tower Shield | shield | — |
| Wylund's Stake | Smithing Hammer | mace | No longer obtainable |
| Xoph's Blood | Amber Amulet | amulet | Drops from Xesht, We That Are One in Twisted Domain |
| Yoke of Suffering | Bloodstone Amulet | amulet | — |
| Yriel's Fostering | Strider Vest | body | — |
| Zaida's Longevity | Ring | ring | Drops from Zarokh, the Temporal |
| Zerphi's Genesis | Heavy Belt | belt | Drops from Trialmaster in The Trial of Chaos |
| Zerphi's Serape | Scalper's Jacket | body | — |
