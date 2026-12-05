-- Jeu de données de démo : 1 prof, 10 élèves (équipes A/B alternées), 1 cours de géographie, 3 notions.
-- Script idempotent (INSERT OR IGNORE, ids fixes), sans saisie utilisateur.

INSERT OR IGNORE INTO utilisateurs (id, pseudo, role, equipe) VALUES
  (1, 'Mme Martin', 'prof', NULL),
  (2, 'Élève démo', 'eleve', 'A'),
  (3, 'Léa Dubois', 'eleve', 'A'),
  (4, 'Tom Moreau', 'eleve', 'B'),
  (5, 'Inès Petit', 'eleve', 'A'),
  (6, 'Hugo Leroy', 'eleve', 'B'),
  (7, 'Chloé Roux', 'eleve', 'A'),
  (8, 'Nathan Blanc', 'eleve', 'B'),
  (9, 'Sara Faure', 'eleve', 'A'),
  (10, 'Louis Girard', 'eleve', 'B'),
  (11, 'Manon Lefèvre', 'eleve', 'A');

INSERT OR IGNORE INTO cours (id, titre, texte) VALUES
  (1, 'Géographie', 'Cours de géographie de démonstration.');

INSERT OR IGNORE INTO notions (id, cours_id, titre, resume, ordre) VALUES
  (1, 1, 'Capitales d''Europe', 'Associer chaque pays européen à sa capitale.', 1),
  (2, 1, 'Fleuves de France', 'Reconnaître les grands fleuves français et leur cours.', 2),
  (3, 1, 'Reliefs et montagnes', 'Situer les grands massifs et reliefs de France.', 3);
