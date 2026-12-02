use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Project {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub url: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Skill {
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub proficiency: String,
    pub proficiency_level: u8,
    /// Classe Tailwind optionnelle pour la couleur de l'icône (ex. "text-orange-600")
    #[serde(default)]
    pub color: String,
    /// Non utilisé : l'icône est choisie d'après "title" (voir skill.rs)
    #[serde(default)]
    #[allow(dead_code)]
    pub icon: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Certification {
    pub title: String,
    pub provider: String,
    pub date: String,
    pub link: String,
    pub badge: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Contact {
    pub contact_type: String,
    pub link: String,
}

/// Une ligne du bloc « neofetch » (ex. OS: Quentin OS)
#[derive(Deserialize, Clone, Debug)]
pub struct Info {
    pub label: String,
    pub value: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct User {
    pub name: String,
    /// Pseudo affiché dans l'invite : « quentin@portfolio »
    #[serde(default)]
    pub handle: String,
    pub title: String,
    pub about: String,
    #[serde(default)]
    pub neofetch: Vec<Info>,
    #[serde(default)]
    pub projects: Vec<Project>,
    pub skills: Vec<Skill>,
    pub certifications: Vec<Certification>,
    pub contacts: Vec<Contact>,
}

impl User {
    pub fn handle(&self) -> String {
        if !self.handle.is_empty() {
            return self.handle.clone();
        }
        self.name
            .split_whitespace()
            .next()
            .unwrap_or("me")
            .to_lowercase()
    }
}

pub fn load_user() -> User {
    let json = include_str!("../data/data.json");
    serde_json::from_str(json).expect("data/data.json est invalide")
}
