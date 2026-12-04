use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database {
        default: env.get("DB_CONNECTION").unwrap_or_else(|| "mysql".into()),
        ..Database::default()
    };

    database
        .add_connection("mysql", ConnectionConfig::new("mysql://root@127.0.0.1/stocklite"))
        .apply_env(env);

    database
}
