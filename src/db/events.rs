//! Events that the database's console commands dispatch.

/// The event `db:monitor` dispatches for each database with at least `--max` open connections.
///
/// Schedule `db:monitor` and listen for the event to hear about a database running out of
/// connections before it refuses them:
///
/// ```
/// use laravel::Application;
/// use laravel::db::events::DatabaseBusy;
/// use laravel::event::Event;
///
/// Application::configure().with_events(|events, _| {
///     events.listen(|event: Event<DatabaseBusy>| async move {
///         tracing::warn!(
///             connection = %event.connection,
///             open_connections = event.open_connections,
///             "A database is running out of connections",
///         );
///     });
/// });
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DatabaseBusy {
    /// The name of the database connection, such as `default`.
    pub connection: String,
    /// How many connections the database server had open.
    pub open_connections: u64,
}
