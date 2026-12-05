//! Jeu de données de démo, chargé depuis des scripts SQL fixes (sans saisie utilisateur).
use sqlx::SqliteConnection;

const COMPTES_COURS: &str = include_str!("../demo/comptes_cours.sql");
const QUESTIONS: &str = include_str!("../demo/questions.sql");

/// Vidage des tables de données, enfants d'abord (ordre sûr pour les clés étrangères).
const VIDER: &str = "DELETE FROM munitions; DELETE FROM etats_questions; \
    DELETE FROM progres_notions; DELETE FROM reponses; DELETE FROM seances; \
    DELETE FROM questions; DELETE FROM notions; DELETE FROM cours; \
    DELETE FROM utilisateurs;";

/// Exécute les deux scripts de démo sur une connexion.
async fn executer_scripts(conn: &mut SqliteConnection) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(COMPTES_COURS).execute(&mut *conn).await?;
    sqlx::raw_sql(QUESTIONS).execute(&mut *conn).await?;
    Ok(())
}

/// Sème le jeu de démo (idempotent).
pub async fn semer(db: &sqlx::SqlitePool) -> Result<(), sqlx::Error> {
    let mut conn = db.acquire().await?;
    executer_scripts(&mut conn).await
}

/// Vide toutes les tables de données puis ressème la démo, en une transaction.
pub async fn reinitialiser(db: &sqlx::SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::raw_sql(VIDER).execute(&mut *tx).await?;
    executer_scripts(&mut tx).await?;
    tx.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

    /// Crée une base mémoire migrée.
    async fn base() -> SqlitePool {
        let db = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&db).await.unwrap();
        db
    }

    /// Compte les lignes d'une requête `SELECT COUNT(*)`.
    async fn compter(db: &SqlitePool, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(db).await.unwrap()
    }

    /// Vérifie les effectifs attendus de la démo.
    async fn verifier_effectifs(db: &SqlitePool) {
        let prof = "SELECT COUNT(*) FROM utilisateurs WHERE role='prof'";
        let eleves = "SELECT COUNT(*) FROM utilisateurs WHERE role='eleve'";
        assert_eq!(compter(db, prof).await, 1);
        assert_eq!(compter(db, eleves).await, 10);
        let equipe_a = "SELECT COUNT(*) FROM utilisateurs WHERE equipe='A'";
        let equipe_b = "SELECT COUNT(*) FROM utilisateurs WHERE equipe='B'";
        assert!(compter(db, equipe_a).await > 0);
        assert!(compter(db, equipe_b).await > 0);
        assert_eq!(compter(db, "SELECT COUNT(*) FROM notions").await, 3);
        let validees = "SELECT COUNT(*) FROM questions WHERE statut='validee'";
        assert_eq!(compter(db, validees).await, 30);
    }

    #[tokio::test]
    async fn semer_cree_les_donnees() {
        let db = base().await;
        semer(&db).await.unwrap();
        verifier_effectifs(&db).await;
    }

    #[tokio::test]
    async fn semer_deux_fois_sans_doublon() {
        let db = base().await;
        semer(&db).await.unwrap();
        semer(&db).await.unwrap();
        verifier_effectifs(&db).await;
    }

    #[tokio::test]
    async fn reinitialiser_restaure() {
        let db = base().await;
        semer(&db).await.unwrap();
        sqlx::query("INSERT INTO progres_notions (utilisateur_id, notion_id) VALUES (2, 1)")
            .execute(&db)
            .await
            .unwrap();
        reinitialiser(&db).await.unwrap();
        assert_eq!(
            compter(&db, "SELECT COUNT(*) FROM progres_notions").await,
            0
        );
        verifier_effectifs(&db).await;
    }
}
