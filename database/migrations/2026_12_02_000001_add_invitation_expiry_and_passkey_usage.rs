use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE team_invitations ADD COLUMN expires_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() + interval '3 days'), ADD COLUMN code UUID NOT NULL UNIQUE DEFAULT gen_random_uuid()").statement().await?;
    tx.query("ALTER TABLE passkeys ADD COLUMN last_used_at TIMESTAMPTZ").statement().await?;
    Ok(())
}
