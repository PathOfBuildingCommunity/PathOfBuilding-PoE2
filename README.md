# Path of Building 2 Community
## Recomendador de builds para PoE2

Desde la lista de personajes, pulsa **Sugerir builds** y escoge clase, ascendencia, gema principal y prioridad. En Windows, extrae el ZIP completo y abre `runtime/Path{space}of{space}Building-PoE2.exe`.

**Generar build local** crea un personaje nuevo con los datos instalados y el motor de cálculo de PoB. Puedes elegir una gema aunque la combinación carezca de guía publicada. El generador compara armas y afijos de equipo raro, rutas conectadas del árbol y hasta cuatro soportes compatibles. Reserva hasta 89 pasivas y 8 puntos de ascendencia para un personaje de nivel 90. Las piezas son objetivos de equipo con tiradas medias. **Skills**, **Items** y **Tree** muestran el resultado editable. **Notes** recoge el DPS contra un jefe estándar, la movilidad, las resistencias por reforzar y, si hay una alternativa compatible, el efecto de cambiar una pieza por un único.

La prioridad de mapas favorece cobertura y movimiento. La prioridad de jefes favorece daño contra un objetivo. La búsqueda compara un conjunto limitado de opciones y construye en torno a una habilidad principal. Las auras sin daño, las rotaciones con varias habilidades y las activaciones que requieren otra habilidad quedan fuera de ese modelo. Los tiempos de mapa y el rendimiento en combate requieren pruebas en el juego.

**Abrir build editable** abre la variante seleccionada de una guía del catálogo.

El catálogo local usa el árbol 0.5 y siete personajes publicados de Deadeye, Pathfinder, Chronomancer, Stormweaver, Titan e Invoker. Cada ficha enlaza la guía original y la entrada de la gema en PoE2DB. Para otras combinaciones, **Buscar guías** abre la búsqueda de PoB Archives con los filtros elegidos.

La prioridad de mapas ordena por cobertura estimada de la habilidad, movilidad efectiva y daño. La prioridad de jefes ordena por DPS de la habilidad seleccionada frente a un jefe estándar en PoB, con las recompensas de misión del personaje y sin activar condiciones manuales de combate. La métrica excluye el daño adicional de una rotación completa. Los tiempos de mapa dependen del trazado, los modificadores y la ejecución del jugador.

Por ejemplo, **Ranger → Deadeye → Ice Shot** ofrece dos configuraciones. Para limpiar, conserva Fork. Para jefes, intercambia ese soporte con Cold Penetration de Bow Shot. **Skills** muestra el resultado, **Items** los objetos con sus modificadores y **Tree** los puntos asignados. Puedes guardar y modificar cada resultado como cualquier personaje de PoB.

## Welcome to Path of Building 2, an offline build planner for Path of Exile 2!

<p float="middle">
  <img alt="Tree tab" src="https://github.com/user-attachments/assets/225bf25f-1ac4-4639-b280-565a24d2a2fc" width="48%" />
  <img alt="Items tab" src="https://github.com/user-attachments/assets/de8e6dc0-1e1a-46c5-b8a4-18877e67d48d" width="48%" />
</p>

## Download
Head over to the [Releases](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/releases) page to download the install wizard or portable zip.

## Features
* Comprehensive offence + defence calculations:
  * Calculate your skill DPS, damage over time, life/mana/ES totals and much more!
  * Can factor in auras, buffs, charges, curses, monster resistances and more, to estimate your effective DPS
  * Also calculates life/mana reservations
  * Shows a summary of character stats in the side bar, as well as a detailed calculations breakdown tab which can show you how the stats were derived
  * Supports all skills and support gems, and most passives and item modifiers
    * Throughout the program, supported modifiers will show in blue and unsupported ones in red
  * Full support for minions
  * Support for party play and support builds
* Passive skill tree planner:
  * Support for jewels including most radius/conversion and timeless jewels
  * Features alternate path tracing (mouse over a sequence of nodes while holding shift, then click to allocate them all)
  * Fully integrated with the offence/defence calculations; see exactly how each node will affect your character!
  * Can import PathOfExile.com and PoEPlanner.com passive tree links; links shortened with PoEURL.com also work
* Skill planner:
  * Add any number of main or supporting skills to your build
  * Supporting skills (auras, curses, buffs) can be toggled on and off
  * Automatically applies Socketed Gem modifiers from the item a skill is socketed into
  * Automatically applies support gems granted by items
* Item planner:
  * Add items from in game by copying and pasting them straight into the program!
  * Automatically adds quality to non-corrupted items
  * Search the trade site for the most impactful items
  * Fully integrated with the offence/defence calculations; see exactly how much of an upgrade a given item is!
  * Contains a searchable database of all uniques that are currently in game (and some that aren't yet!)
    * You can choose the modifier rolls when you add a unique to your build
    * Includes all league-specific items and legacy variants
  * Features an item crafting system:
    * You can select from any of the game's base item types
    * You can select prefix/suffix modifiers from lists
    * Custom modifiers can be added, with Master and Essence modifiers available
  * Also contains a database of rare item templates:
    * Allows you to create rare items for your build to approximate the gear you will be using
    * Choose which modifiers appear on each item, and the rolls for each modifier, to suit your needs
    * Has templates that should cover the majority of builds
* Other features:
  * You can import passive tree, items, and skills from existing characters
  * Share builds with other users by generating a share code
  * Automatic updating; most updates will only take a couple of seconds to apply

## Changelog
You can find the full version history [here](CHANGELOG.md).

## Contribute
You can find instructions on how to contribute code and bug reports [here](CONTRIBUTING.md).

## Licence
[MIT](https://opensource.org/licenses/MIT)

For 3rd-party licences, see [LICENSE](LICENSE.md).
The licencing information is considered to be part of the documentation.
