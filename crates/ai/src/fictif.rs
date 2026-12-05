//! Contenu fixe de la source fictive : sans réseau, sans clé, déterministe.
use crate::{NotionGeneree, QuestionGeneree};

/// Construit une question à 4 choix.
fn q(enonce: &str, choix: [&str; 4], bonne: u8, explication: &str, d: u8) -> QuestionGeneree {
    QuestionGeneree {
        enonce: enonce.into(),
        choix: choix.iter().map(|c| c.to_string()).collect(),
        bonne_reponse: bonne,
        explication: explication.into(),
        difficulte: d,
    }
}

/// Notion sur les fractions.
fn fractions() -> NotionGeneree {
    NotionGeneree {
        titre: "Les fractions".into(),
        resume: "Une fraction exprime une partie d'un tout.".into(),
        questions: vec![
            q(
                "Combien font 1/2 + 1/2 ?",
                ["1/4", "1", "2", "1/2"],
                1,
                "Deux moitiés font un entier.",
                1,
            ),
            q(
                "Quelle fraction est égale à 2/4 ?",
                ["1/2", "1/4", "2/3", "3/4"],
                0,
                "2/4 se simplifie en 1/2.",
                1,
            ),
            q(
                "Combien font 3/4 - 1/4 ?",
                ["1/4", "2/4 soit 1/2", "3/8", "4/4"],
                1,
                "On soustrait les numérateurs : 3 - 1 = 2.",
                2,
            ),
            q(
                "Quelle fraction est la plus grande ?",
                ["1/3", "1/5", "1/2", "1/8"],
                2,
                "Plus le dénominateur est petit, plus la part est grande.",
                3,
            ),
        ],
    }
}

/// Notion sur la géographie de la France.
fn geographie() -> NotionGeneree {
    NotionGeneree {
        titre: "La géographie de la France".into(),
        resume: "Villes, fleuves et mers de la France.".into(),
        questions: vec![
            q(
                "Quelle est la capitale de la France ?",
                ["Lyon", "Marseille", "Paris", "Lille"],
                2,
                "Paris est la capitale de la France.",
                1,
            ),
            q(
                "Quel fleuve traverse Paris ?",
                ["La Loire", "La Seine", "Le Rhône", "La Garonne"],
                1,
                "La Seine traverse Paris.",
                1,
            ),
            q(
                "Quelle mer borde le sud de la France ?",
                [
                    "La Baltique",
                    "La mer du Nord",
                    "La Méditerranée",
                    "La mer Noire",
                ],
                2,
                "La côte sud donne sur la Méditerranée.",
                2,
            ),
            q(
                "Quel est le plus haut sommet des Alpes ?",
                [
                    "Le Mont Blanc",
                    "Le Puy de Dôme",
                    "Le Canigou",
                    "Le Ventoux",
                ],
                0,
                "Le Mont Blanc culmine à environ 4 800 m.",
                3,
            ),
        ],
    }
}

/// Notion sur le cycle de l'eau.
fn cycle_eau() -> NotionGeneree {
    NotionGeneree {
        titre: "Le cycle de l'eau".into(),
        resume: "L'eau circule entre mers, air et sol.".into(),
        questions: vec![
            q(
                "Comment s'appelle le passage de l'eau liquide à la vapeur ?",
                [
                    "La fusion",
                    "L'évaporation",
                    "La solidification",
                    "La condensation",
                ],
                1,
                "L'évaporation transforme l'eau liquide en vapeur.",
                1,
            ),
            q(
                "À quelle température l'eau bout-elle au niveau de la mer ?",
                ["50 °C", "80 °C", "100 °C", "120 °C"],
                2,
                "L'eau bout à 100 °C à pression normale.",
                1,
            ),
            q(
                "Que forme la vapeur d'eau en refroidissant en altitude ?",
                ["Des nuages", "Du sable", "Du vent", "Des roches"],
                0,
                "La condensation forme de fines gouttelettes : les nuages.",
                2,
            ),
            q(
                "Quel changement d'état transforme l'eau liquide en glace ?",
                [
                    "La sublimation",
                    "La fusion",
                    "L'ébullition",
                    "La solidification",
                ],
                3,
                "Le passage liquide vers solide est la solidification.",
                2,
            ),
        ],
    }
}

/// Les trois notions fixes (3 × 4 questions).
pub fn notions_fixes() -> Vec<NotionGeneree> {
    vec![fractions(), geographie(), cycle_eau()]
}
