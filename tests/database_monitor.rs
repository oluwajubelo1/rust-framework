use laravel::Application;
use laravel::config::Env;
use laravel::config::database::ConnectionConfig;
use laravel::db::events::DatabaseBusy;
use laravel::event;
use laravel::testing::MakesConsoleRequests;

/// An application whose default connection is `name`.
fn application(name: &'static str, connection: ConnectionConfig) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "local")]))
        .with_config(move |config, _| {
            config.database.default = name.into();
            config.database.connections.insert(name.into(), connection);
        })
        .create()
}

fn memory() -> ConnectionConfig {
    let mut config = ConnectionConfig::new("sqlite::memory:");
    config.max_connections = 1;
    config
}

/// The listing's row for `connection`, with its columns separated by single spaces.
fn row(output: &str, connection: &str) -> String {
    output
        .lines()
        .find(|line| line.starts_with(connection))
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default()
}

#[tokio::test]
async fn sqlite_lists_the_connection_without_a_count_or_a_status() {
    let app = application("primary", memory());
    app.scope(async || {
        let events = event::fake();
        let monitor = app.command("db:monitor --max=1").await;
        monitor.assert_successful();
        assert_eq!(row(monitor.output(), "primary"), "primary");
        events.assert_not_dispatched::<DatabaseBusy>();
    })
    .await;
}

#[tokio::test]
async fn max_must_be_positive_and_connections_must_exist() {
    let app = application("primary", memory());
    app.command("db:monitor --max=0").await.assert_failed();
    app.command("db:monitor --databases=primary,missing")
        .await
        .assert_failed()
        .assert_error_output_contains("missing");
}

/// The monitor's own connection is open while it counts, so `--max=1` always finds the server busy.
#[cfg(any(feature = "database-postgres", feature = "database-mysql"))]
async fn counts_the_servers_open_connections(url: String) {
    let app = application("server", ConnectionConfig::new(url));
    app.scope(async || {
        let events = event::fake();
        let monitor = app.command("db:monitor --max=1").await;
        monitor.assert_successful();
        let busy = row(monitor.output(), "server");
        assert!(busy.ends_with(" busy"), "{busy}");
        events.assert_dispatched_where::<DatabaseBusy>(|event| {
            event.connection == "server" && busy == format!("server {} busy", event.open_connections)
        });

        let monitor = app.command("db:monitor --databases=server --max=100000").await;
        monitor.assert_successful();
        let ok = row(monitor.output(), "server");
        assert!(ok.ends_with(" ok"), "{ok}");
        events.assert_dispatched_times::<DatabaseBusy>(1);
    })
    .await;
}

#[cfg(feature = "database-postgres")]
#[tokio::test]
#[ignore = "requires LARAVEL_TEST_POSTGRES_URL pointing to a disposable database"]
async fn postgres_counts_its_open_connections() -> laravel::Result<()> {
    counts_the_servers_open_connections(std::env::var("LARAVEL_TEST_POSTGRES_URL")?).await;
    Ok(())
}

#[cfg(feature = "database-mysql")]
#[tokio::test]
#[ignore = "requires LARAVEL_TEST_MYSQL_URL pointing to a disposable MySQL or MariaDB database"]
async fn mysql_counts_its_open_connections() -> laravel::Result<()> {
    counts_the_servers_open_connections(crate::support::mysql_or_mariadb_url().await?).await;
    Ok(())
}

#[cfg(feature = "database-mysql")]
#[tokio::test]
#[ignore = "requires LARAVEL_TEST_MARIADB_URL pointing to a disposable MariaDB 11.7 or later database"]
async fn mariadb_counts_its_open_connections() -> laravel::Result<()> {
    counts_the_servers_open_connections(std::env::var("LARAVEL_TEST_MARIADB_URL")?).await;
    Ok(())
}
