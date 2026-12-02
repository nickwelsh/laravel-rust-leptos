use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE teams (id BIGSERIAL PRIMARY KEY, slug VARCHAR(255) UNIQUE NOT NULL, name VARCHAR(255) NOT NULL, owner_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE, personal BOOLEAN NOT NULL DEFAULT FALSE)",
        "CREATE UNIQUE INDEX personal_team_owner ON teams(owner_id) WHERE personal",
        "CREATE TABLE memberships (team_id BIGINT REFERENCES teams(id) ON DELETE CASCADE, user_id BIGINT REFERENCES users(id) ON DELETE CASCADE, role VARCHAR(10) NOT NULL CHECK (role IN ('owner','admin','member')), PRIMARY KEY(team_id,user_id))",
        "CREATE TABLE team_invitations (id BIGSERIAL PRIMARY KEY, team_id BIGINT NOT NULL REFERENCES teams(id) ON DELETE CASCADE, email VARCHAR(255) NOT NULL, role VARCHAR(10) NOT NULL CHECK (role IN ('admin','member')), UNIQUE(team_id,email))",
        "ALTER TABLE users ADD COLUMN current_team_id BIGINT REFERENCES teams(id) ON DELETE SET NULL",
        "INSERT INTO teams (name,slug,owner_id,personal) SELECT name || '''s Team', 'personal-' || id, id, TRUE FROM users",
        "INSERT INTO memberships (team_id,user_id,role) SELECT id,owner_id,'owner' FROM teams",
        "UPDATE users SET current_team_id=teams.id FROM teams WHERE teams.owner_id=users.id AND teams.personal",
        "CREATE TABLE authenticators (user_id BIGINT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE, secret TEXT NOT NULL, confirmed BOOLEAN NOT NULL DEFAULT FALSE, last_step BIGINT NOT NULL DEFAULT -1)",
        "CREATE TABLE recovery_codes (user_id BIGINT REFERENCES users(id) ON DELETE CASCADE, cipher TEXT NOT NULL, PRIMARY KEY(user_id,cipher))",
        "ALTER TABLE users ADD COLUMN passkey_handle UUID UNIQUE NOT NULL DEFAULT gen_random_uuid()",
        "CREATE TABLE passkeys (id BIGSERIAL PRIMARY KEY, user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE, credential_id TEXT NOT NULL UNIQUE, name VARCHAR(255) NOT NULL, credential TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
