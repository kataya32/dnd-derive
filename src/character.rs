use gpui::{Context, SharedString};

use crate::character::Class::Barbarian;

#[derive(Clone, PartialEq, Eq, Default)]
pub enum AdvancementType {
    #[default]
    Milestone,
    Xp,
}

#[derive(Clone, PartialEq, Eq, Default)]
pub enum EncumbranceType {
    #[default]
    Standard,
    Variant,
    None,
}

#[derive(Clone, PartialEq, Eq, Default)]
pub enum AbilityGenMethod {
    #[default]
    ManualRoll,
    // PointBuy, StandardArray, etc. later
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct CharacterId(usize);

impl CharacterId {
    pub fn to_usize(&self) -> usize {
        self.0
    }
}

/// Shared Character Store
pub struct CharacterStore {
    characters: Vec<CharacterSheet>,
}

impl CharacterStore {
    pub fn new() -> Self {
        Self {
            characters: vec![
                CharacterSheet {
                    id: CharacterId(0),
                    character_name: "Aragorn".into(),
                    base_class: Class::Ranger,
                    sub_classes: Vec::new(),
                    multiclasses: Vec::new(),
                    level: 5,
                    strength: Stat::new(16),
                    dexterity: Stat::new(14),
                    constitution: Stat::new(14),
                    intelligence: Stat::new(12),
                    wisdom: Stat::new(14),
                    charisma: Stat::new(14),
                    inspiration: false,
                    background: Background::Custom,
                    skills: Skills {
                        animal_handling: Skill {
                            stat: StatType::Wisdom,
                            proficient: true,
                            expertise: false,
                        },
                        perception: Skill {
                            stat: StatType::Wisdom,
                            proficient: true,
                            expertise: false,
                        },
                        survival: Skill {
                            stat: StatType::Wisdom,
                            proficient: true,
                            expertise: false,
                        },
                        stealth: Skill {
                            stat: StatType::Dexterity,
                            proficient: true,
                            expertise: false,
                        },
                        ..Skills::default()
                    },
                },
                CharacterSheet {
                    id: CharacterId(1),
                    character_name: "Gandalf".into(),
                    base_class: Class::Wizard,
                    sub_classes: Vec::new(),
                    multiclasses: Vec::new(),
                    level: 12,
                    strength: Stat::new(10),
                    dexterity: Stat::new(12),
                    constitution: Stat::new(14),
                    intelligence: Stat::new(18),
                    wisdom: Stat::new(16),
                    charisma: Stat::new(14),
                    inspiration: false,
                    background: Background::Acolyte,
                    skills: Skills {
                        arcana: Skill {
                            stat: StatType::Intelligence,
                            proficient: true,
                            expertise: true,
                        },
                        history: Skill {
                            stat: StatType::Intelligence,
                            proficient: true,
                            expertise: false,
                        },
                        insight: Skill {
                            stat: StatType::Wisdom,
                            proficient: true,
                            expertise: false,
                        },
                        religion: Skill {
                            stat: StatType::Intelligence,
                            proficient: true,
                            expertise: false,
                        },
                        ..Skills::default()
                    },
                },
            ],
        }
    }

    pub fn characters(&self) -> &[CharacterSheet] {
        &self.characters
    }

    pub fn add(&mut self, character: CharacterSheet, cx: &mut Context<Self>) {
        self.characters.push(character);
        cx.notify();
    }

    pub fn get(&self, id: CharacterId) -> Option<&CharacterSheet> {
        self.characters.iter().find(|c| c.id == id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Background {
    Acolyte,
    Artisan,
    Charlatan,
    Criminal,
    Entertainer,
    Farmer,
    Guard,
    Guide,
    Hermit,
    Merchant,
    Noble,
    Sage,
    Sailor,
    Scribe,
    Soldier,
    Wayfarer,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skills {
    pub acrobatics: Skill,
    pub animal_handling: Skill,
    pub arcana: Skill,
    pub athletics: Skill,
    pub deception: Skill,
    pub history: Skill,
    pub insight: Skill,
    pub intimidation: Skill,
    pub investigation: Skill,
    pub medicine: Skill,
    pub nature: Skill,
    pub perception: Skill,
    pub performance: Skill,
    pub persuasion: Skill,
    pub religion: Skill,
    pub sleight_of_hand: Skill,
    pub stealth: Skill,
    pub survival: Skill,
}

impl Skills {
    pub fn entries(&self) -> [(&'static str, &Skill); 18] {
        [
            ("Acrobatics", &self.acrobatics),
            ("Animal Handling", &self.animal_handling),
            ("Arcana", &self.arcana),
            ("Athletics", &self.athletics),
            ("Deception", &self.deception),
            ("History", &self.history),
            ("Insight", &self.insight),
            ("Intimidation", &self.intimidation),
            ("Investigation", &self.investigation),
            ("Medicine", &self.medicine),
            ("Nature", &self.nature),
            ("Perception", &self.perception),
            ("Performance", &self.performance),
            ("Persuasion", &self.persuasion),
            ("Religion", &self.religion),
            ("Sleight of Hand", &self.sleight_of_hand),
            ("Stealth", &self.stealth),
            ("Survival", &self.survival),
        ]
    }
}

impl Default for Skills {
    fn default() -> Self {
        Self {
            acrobatics: Skill::new(StatType::Dexterity),
            animal_handling: Skill::new(StatType::Wisdom),
            arcana: Skill::new(StatType::Intelligence),
            athletics: Skill::new(StatType::Strength),
            deception: Skill::new(StatType::Charisma),
            history: Skill::new(StatType::Intelligence),
            insight: Skill::new(StatType::Wisdom),
            intimidation: Skill::new(StatType::Charisma),
            investigation: Skill::new(StatType::Intelligence),
            medicine: Skill::new(StatType::Wisdom),
            nature: Skill::new(StatType::Intelligence),
            perception: Skill::new(StatType::Wisdom),
            performance: Skill::new(StatType::Charisma),
            persuasion: Skill::new(StatType::Charisma),
            religion: Skill::new(StatType::Intelligence),
            sleight_of_hand: Skill::new(StatType::Dexterity),
            stealth: Skill::new(StatType::Dexterity),
            survival: Skill::new(StatType::Wisdom),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skill {
    pub stat: StatType,
    pub proficient: bool,
    pub expertise: bool,
}

impl Skill {
    pub fn new(stat: StatType) -> Self {
        Self {
            stat,
            proficient: false,
            expertise: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatType {
    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}

impl StatType {
    pub fn abbr(&self) -> &'static str {
        match self {
            StatType::Strength => "Str",
            StatType::Dexterity => "Dex",
            StatType::Constitution => "Con",
            StatType::Intelligence => "Int",
            StatType::Wisdom => "Wis",
            StatType::Charisma => "Cha",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Stat {
    pub score: u8,
    pub modifier: i8,
}

impl Stat {
    pub fn new(score: u8) -> Stat {
        let mut stat = Self {
            score: 0,
            modifier: 0,
        };
        stat.set(score);
        stat
    }

    pub fn set(&mut self, score: u8) {
        self.score = score;
        let modifier = match score {
            1 => -5,
            2 | 3 => -4,
            4 | 5 => -3,
            6 | 7 => -2,
            8 | 9 => -1,
            10 | 11 => 0,
            12 | 13 => 1,
            14 | 15 => 2,
            16 | 17 => 3,
            18 | 19 => 4,
            20 | 21 => 5,
            22 | 23 => 6,
            24 | 25 => 7,
            26 | 27 => 8,
            28 | 29 => 9,
            30 => 10,
            _ => 0,
        };
        self.modifier = modifier;
    }
}

#[derive(Clone)]
pub struct CharacterSheet {
    pub id: CharacterId,
    pub character_name: SharedString,
    pub base_class: Class,
    pub sub_classes: Vec<Class>,
    pub multiclasses: Vec<Class>,
    pub level: u8,
    // Stats
    pub strength: Stat,
    pub dexterity: Stat,
    pub constitution: Stat,
    pub intelligence: Stat,
    pub wisdom: Stat,
    pub charisma: Stat,
    //---
    pub inspiration: bool,
    pub background: Background,
    // Skills
    pub skills: Skills,
    // ---
    // add race, portrait, etc. later
}

impl Default for CharacterSheet {
    fn default() -> Self {
        Self {
            id: CharacterId(0),
            character_name: SharedString::new("Name"),
            base_class: Class::Barbarian,
            sub_classes: Vec::new(),
            multiclasses: Vec::new(),
            level: 1,
            strength: Stat::new(10),
            dexterity: Stat::new(10),
            constitution: Stat::new(10),
            intelligence: Stat::new(10),
            wisdom: Stat::new(10),
            charisma: Stat::new(10),
            inspiration: false,
            background: Background::Acolyte,
            skills: Skills::default(),
        }
    }
}

impl CharacterSheet {
    pub fn stat(&self, stat_type: StatType) -> &Stat {
        match stat_type {
            StatType::Strength => &self.strength,
            StatType::Dexterity => &self.dexterity,
            StatType::Constitution => &self.constitution,
            StatType::Intelligence => &self.intelligence,
            StatType::Wisdom => &self.wisdom,
            StatType::Charisma => &self.charisma,
        }
    }

    pub fn skill_modifier(&self, skill: &Skill) -> i8 {
        let base_mod = self.stat(skill.stat).modifier;
        let pb = self.proficiency_bonus() as i8;
        if skill.expertise {
            base_mod + (pb * 2)
        } else if skill.proficient {
            base_mod + pb
        } else {
            base_mod
        }
    }

    pub fn proficiency_bonus(&self) -> u8 {
        match self.level {
            1 | 2 | 3 | 4 => 2,
            5 | 6 | 7 | 8 => 3,
            9 | 10 | 11 | 12 => 4,
            13 | 14 | 15 | 16 => 5,
            17 | 18 | 19 | 20 => 6,
            21 | 22 | 23 | 24 => 7,
            25 | 26 | 27 | 28 => 8,
            29 | 30 => 9,
            _ => 0,
        }
    }
}

// ToDo: Needs implemented
pub fn saving_throw(_stat_type: StatType) -> i8 {
    0
}

// ToDo: Needs Implemented
pub fn saving_throw_proficiency() -> i8 {
    0
}

#[derive(Clone, Default)]
pub struct CharacterCreationState {
    pub name: String,
    pub sources: Vec<String>, // PHB, Xanathar's, etc.
    pub advancement: AdvancementType,
    pub encumbrance: EncumbranceType,
    pub ignore_coin_weight: bool,
    pub selected_class: Option<String>,
    pub level: u8,
    pub background: Option<String>,
    pub race: Option<String>,
    pub ability_method: AbilityGenMethod,
    // ... spells, equipment, etc.
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Artificer,
    Barbarian,
    Bard,
    Cleric,
    Druid,
    Fighter,
    Monk,
    Paladin,
    Ranger,
    Rogue,
    Sorcerer,
    Warlock,
    Wizard,
}

impl std::fmt::Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Class::Artificer => write!(f, "Artificer"),
            Class::Barbarian => write!(f, "Barbarian"),
            Class::Bard => write!(f, "Bard"),
            Class::Cleric => write!(f, "Cleric"),
            Class::Druid => write!(f, "Druid"),
            Class::Fighter => write!(f, "Fighter"),
            Class::Monk => write!(f, "Monk"),
            Class::Paladin => write!(f, "Paladin"),
            Class::Ranger => write!(f, "Ranger"),
            Class::Rogue => write!(f, "Rogue"),
            Class::Sorcerer => write!(f, "Sorcerer"),
            Class::Warlock => write!(f, "Warlock"),
            Class::Wizard => write!(f, "Wizard"),
        }
    }
}
