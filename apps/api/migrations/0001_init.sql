CREATE TABLE utilisateurs (
  id INTEGER PRIMARY KEY,
  pseudo TEXT NOT NULL UNIQUE,
  role TEXT NOT NULL CHECK (role IN ('eleve','prof')),
  equipe TEXT CHECK (equipe IN ('A','B')),
  visible_podium INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE cours (id INTEGER PRIMARY KEY, titre TEXT NOT NULL, texte TEXT NOT NULL);
CREATE TABLE notions (
  id INTEGER PRIMARY KEY,
  cours_id INTEGER NOT NULL REFERENCES cours(id),
  titre TEXT NOT NULL,
  resume TEXT NOT NULL,
  ordre INTEGER NOT NULL
);
CREATE TABLE questions (
  id INTEGER PRIMARY KEY,
  notion_id INTEGER NOT NULL REFERENCES notions(id),
  enonce TEXT NOT NULL,
  choix_json TEXT NOT NULL,
  bonne_reponse INTEGER NOT NULL,
  explication TEXT NOT NULL,
  difficulte INTEGER NOT NULL CHECK (difficulte BETWEEN 1 AND 3),
  statut TEXT NOT NULL DEFAULT 'brouillon' CHECK (statut IN ('brouillon','validee'))
);
CREATE TABLE seances (
  utilisateur_id INTEGER NOT NULL REFERENCES utilisateurs(id),
  jour TEXT NOT NULL,
  notion_id INTEGER NOT NULL REFERENCES notions(id),
  questions_json TEXT NOT NULL,
  terminee_le TEXT,
  PRIMARY KEY (utilisateur_id, jour)
);
CREATE TABLE reponses (
  id INTEGER PRIMARY KEY,
  utilisateur_id INTEGER NOT NULL REFERENCES utilisateurs(id),
  question_id INTEGER NOT NULL REFERENCES questions(id),
  jour_seance TEXT NOT NULL,
  repondu_le TEXT NOT NULL,
  choix INTEGER NOT NULL,
  correcte INTEGER NOT NULL,
  corrige_erreur INTEGER NOT NULL DEFAULT 0,
  UNIQUE (utilisateur_id, question_id, repondu_le)
);
CREATE TABLE progres_notions (
  utilisateur_id INTEGER NOT NULL REFERENCES utilisateurs(id),
  notion_id INTEGER NOT NULL REFERENCES notions(id),
  niveau INTEGER NOT NULL DEFAULT 1,
  reussites_suite INTEGER NOT NULL DEFAULT 0,
  echecs_suite INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (utilisateur_id, notion_id)
);
CREATE TABLE etats_questions (
  utilisateur_id INTEGER NOT NULL REFERENCES utilisateurs(id),
  question_id INTEGER NOT NULL REFERENCES questions(id),
  deja_reussie INTEGER NOT NULL DEFAULT 0,
  ratee INTEGER NOT NULL DEFAULT 0,
  a_revoir_le TEXT,
  PRIMARY KEY (utilisateur_id, question_id)
);
CREATE TABLE munitions (
  id INTEGER PRIMARY KEY,
  utilisateur_id INTEGER NOT NULL REFERENCES utilisateurs(id),
  montant INTEGER NOT NULL,
  jour TEXT NOT NULL,
  motif TEXT NOT NULL CHECK (motif IN ('reussite','rattrapage','depense'))
);
