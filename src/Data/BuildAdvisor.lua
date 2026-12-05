-- Snapshots of published characters for the 0_5 tree. Each variant points to
-- an existing socket group in the active skill set. DPS is PoB CombinedDPS
-- against a Standard Boss with quest rewards and no manual combat conditions.
-- Coverage is an editorial ordering: pack clearing, mixed use, single target.
return {
	{
		file = "lightning-arrow", class = "Ranger", asc = "Deadeye", movement = 69,
		source = "https://pobarchives.com/build/6NkjrgmK",
		clear = "Los rayos de Lightning Arrow alcanzan enemigos cercanos tras el impacto.",
		boss = "Coloca Lightning Rod y dispara Lightning Arrow para activar las varas.",
		risk = "Headhunter pierde valor sin monstruos raros. Las varas requieren preparación.",
		unique = "Headhunter para mapas. Kalandra's Touch replica el otro anillo.",
		rare = "Arco raro: prefijos de daño físico y frío añadido. Sufijos de crítico y niveles de proyectiles.",
		variants = {
			{ skill = "Lightning Arrow", group = 7, dps = 114441, coverage = 3 },
			{ skill = "Lightning Rod", group = 3, dps = 143813, coverage = 2 },
		},
	},
	{
		file = "ice-shot", class = "Ranger", asc = "Deadeye", movement = 43.6,
		source = "https://pobarchives.com/build/Tc3yHgtG",
		clear = "Ice Shot abre un cono al impactar. Fork y Herald of Ice cubren los grupos.",
		boss = "Usa Freezing Mark y busca una ventana para cargar Snipe.",
		risk = "El cono depende de la posición. Cargar Snipe te expone a los golpes.",
		unique = "Cadiro's Gambit y Headhunter forman parte del equipo de referencia.",
		rare = "Arco raro: prefijos de físico y frío añadido. Sufijos de velocidad de ataque y crítico.",
		variants = {
			{ skill = "Ice Shot", group = 6, dps = 154708, coverage = 3 },
			{
				skill = "Ice Shot", title = "Ice Shot · penetración", group = 6, dps = 180985, coverage = 2,
				swap = { "Ice Shot/Fork", "Bow Shot/Cold Penetration" },
				adjustment = "Cold Penetration pasa a Ice Shot y Fork a Bow Shot.",
				clear = "Ice Shot conserva el cono y Herald of Ice. Pierde la bifurcación de Fork.",
				boss = "Cold Penetration ayuda contra la resistencia al frío del objetivo.",
			},
			{ skill = "Snipe", group = 8, dps = 41785, coverage = 1 },
		},
	},
	{
		file = "ritual", class = "Ranger", asc = "Pathfinder", movement = 38.7,
		source = "https://pobarchives.com/build/mXfb836X",
		clear = "Nova Projectiles y Fork reparten Ice Shot en varias direcciones durante el Ritual.",
		boss = "Mantén el objetivo en la zona de Tornado Shot y concentra los disparos.",
		risk = "El perfil usa Mageblood y un arco avanzado. Tiene 73% de resistencia al rayo.",
		unique = "Mageblood y Cadiro's Gambit. Revisa las resistencias al sustituirlos.",
		rare = "Arco raro: prefijos de daño físico local. Sufijos de nivel de proyectiles y daño crítico.",
		variants = { { skill = "Ice Shot", group = 3, dps = 1312351, coverage = 3 } },
	},
	{
		file = "frost-darts", class = "Sorceress", asc = "Chronomancer", movement = 26.1,
		source = "https://pobarchives.com/build/3cPTBNHw",
		clear = "Ice Nova cubre el entorno inmediato. Frost Darts permite atacar desde lejos.",
		boss = "Combina Frost Bomb y Elemental Weakness antes de la ventana de Frost Darts.",
		risk = "Ice Nova exige acercarse. El perfil final depende de piezas de crítico avanzadas.",
		unique = "Maligaro's Virtuosity e Ingenuity en el conjunto final.",
		rare = "Varita rara: prioriza prefijos de daño extra de frío y sufijos de velocidad de lanzamiento.",
		variants = {
			{ skill = "Ice Nova", group = 2, dps = 41854, coverage = 3 },
			{ skill = "Frost Darts", group = 1, dps = 52494, coverage = 2 },
		},
	},
	{
		file = "spark", class = "Sorceress", asc = "Stormweaver", movement = 26.1,
		source = "https://pobarchives.com/build/6jfVG8iR",
		clear = "Los proyectiles de Spark con Pierce III atraviesan grupos en pasillos.",
		boss = "Firestorm cubre una zona fija. El conjunto también activa Comet.",
		risk = "Un jefe móvil sale de Firestorm. Archmage exige mantener el maná disponible.",
		unique = "Adonia's Ego y Cloak of Defiance en el conjunto de maná.",
		rare = "Botas raras: prefijos de movimiento y maná. Sufijos de resistencia al frío y al caos.",
		variants = {
			{ skill = "Spark", group = 9, dps = 4289, coverage = 3 },
			{ skill = "Firestorm", group = 10, dps = 3079, coverage = 2 },
		},
	},
	{
		file = "mace-strike", class = "Warrior", asc = "Titan", movement = 23.5,
		source = "https://pobarchives.com/build/GyTQgi4j",
		clear = "Prepara el aturdimiento y usa Boneshatter con Impact Shockwave entre los grupos.",
		boss = "Mantén el contacto con Mace Strike y usa Leap Slam para reposicionarte.",
		risk = "El daño cae al alejarse del jefe. Boneshatter necesita un objetivo listo para aturdir.",
		unique = "Brutus' Lead Sprinkler aprovecha la fuerza del personaje.",
		rare = "Botas raras: prefijos de movimiento y vida. Sufijos de fuerza y resistencias.",
		variants = {
			{ skill = "Boneshatter", group = 11, dps = 13302, coverage = 3 },
			{ skill = "Mace Strike", group = 1, dps = 33109, coverage = 1 },
		},
	},
	{
		file = "flicker-strike", class = "Monk", asc = "Invoker", movement = 30,
		source = "https://pobarchives.com/build/EMyQHajH",
		clear = "Flicker Strike salta entre objetivos. Falling Thunder cubre grupos con proyectiles.",
		boss = "Reserva cargas de poder para las ventanas en las que puedas atacar al jefe.",
		risk = "Sin cargas pierdes repeticiones. La resistencia al caos del perfil es del 17%.",
		unique = "Shavronne's Satchel y Lavianga's Spirits en el equipo de referencia.",
		rare = "Bastón raro: prefijos de frío y rayo añadido. Sufijos de velocidad de ataque y crítico.",
		variants = {
			{ skill = "Flicker Strike", group = 2, dps = 614142, coverage = 3 },
			{ skill = "Falling Thunder", group = 9, dps = 101629, coverage = 3 },
		},
	},
}
