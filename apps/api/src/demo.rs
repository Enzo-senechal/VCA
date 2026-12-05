//! Comptes minimaux de démo. La partie 2 complète le jeu de données.
pub async fn semer(db: &sqlx::SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT OR IGNORE INTO utilisateurs (id, pseudo, role, equipe) VALUES \
         (1, 'Prof démo', 'prof', NULL), (2, 'Élève démo', 'eleve', 'A')",
    )
    .execute(db)
    .await?;
    Ok(())
}
