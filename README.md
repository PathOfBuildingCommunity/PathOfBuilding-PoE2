# Path of Building 2 Community
## Recomendador de builds para PoE2

Desde la lista de personajes, pulsa **Sugerir builds** y escoge clase, ascendencia, gema objetivo y prioridad. En Windows, extrae el ZIP completo y abre `runtime/Path{space}of{space}Building-PoE2.exe`.

**Generar build local** crea un personaje nuevo con los datos instalados y el motor de cálculo de PoB. Puedes elegir una gema aunque la combinación carezca de guía publicada. El generador compara armas y afijos de equipo raro, rutas conectadas del árbol y hasta cuatro soportes compatibles. El selector de **Tree** incluye cinco árboles acumulativos, de niveles 20, 30, 50, 70 y 90. Los puntos corresponden al nivel y a los libros de pasivas de las zonas de campaña alcanzadas. Se presupone que has terminado las pruebas para obtener 0, 2, 4, 6 y 8 puntos de ascendencia respectivamente. Al nivel 90 se asignan las 113 pasivas ordinarias disponibles y los puntos adicionales que otorgue la configuración. Las piezas son objetivos de equipo con tiradas medias. **Skills**, **Items** y **Tree** muestran el resultado editable. **Notes** recoge el DPS contra un jefe estándar, la movilidad, las resistencias por reforzar y, si hay una alternativa compatible, el efecto de cambiar una pieza por un único.

El selector cruza **todas** las entradas de las dos tablas de grabado de PoE2DB con las gemas de esta versión del motor. También contrasta los soportes con el catálogo de soportes de PoE2DB. Son instantáneas locales. El generador funciona sin conexión. [Gemas de habilidad](https://poe2db.tw/us/Skill_Gems) · [Gemas de espíritu](https://poe2db.tw/us/Spirit_Gems) · [Soportes](https://poe2db.tw/us/Support_Gems)

Puedes elegir una **gema objetivo** que haga daño, reserve espíritu, mejore otra habilidad o active gemas engarzadas. Para las de utilidad, el generador recorre el catálogo, prueba las habilidades de daño compatibles con las condiciones del objetivo y optimiza hasta tres configuraciones válidas de mayor puntuación preliminar. El resultado conserva la gema elegida y explica qué habilidad aporta el DPS. Con **Blink** compara también la recarga del teletransporte. **Cast on Dodge** necesita la voltereta normal. [Blink en PoE2DB](https://poe2db.tw/us/Blink) · [Mecánica del teletransporte en la wiki](https://www.poe2wiki.net/wiki/Blink)

**Skills** contiene los grupos de movimiento, preparación y daño a jefes que pasan las comprobaciones de equipo, atributos y reserva. La prioridad de mapas favorece cobertura y movimiento. La de jefes favorece daño contra un objetivo. **Notes** recoge la rotación, los requisitos de desbloqueo y las limitaciones. Los cálculos de nivel 90 y la búsqueda por puntuación sirven para comparar candidatos. Las mecánicas dependientes del enemigo, la ejecución de la rotación y los tiempos de mapa requieren pruebas dentro del juego.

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
