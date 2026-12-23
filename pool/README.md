# pool

A pool of connections, generic over the driver: `get` lends an idle connection or opens a new one, up to a limit,
and otherwise waits for one to come free; a lease gives its connection back when it is dropped. For database and
Redis clients and anything else that is costly to open. Its design is CeeSafe's ADR 0401
(`spec/decisions/0401-a-connection-pool.md` in CeeSafe/CeeSafe). No dependencies, no C.

```ceesafe
import pool.ConnectionPool;
import pool.PoolManager;
import pool.PoolOptions;

struct Postgres { url: String; }

impl PoolManager<PgConnection, PgError> for Postgres {
    async fn connect(borrow this) -> Result<PgConnection, PgError> => await PgConnection.connect(this.url.view());
    async fn check(borrow this, c: borrow mut PgConnection) -> bool => (await c.execute("SELECT 1")).isOk();
    @effects()
    fn reusable(borrow this, c: borrow PgConnection) -> bool => !c.inTransaction();
}

let pool = ConnectionPool.create(Postgres { url: url }, PoolOptions.defaults().withMaxSize(20))?;
var lease = await pool.get()?;                // Result<Lease<…>, PoolError<PgError>>
await lease.connection().execute("…");        // borrow mut PgConnection
// the connection goes back when `lease` is dropped
```

## API

- `PoolManager<C, E>`: `connect` opens a connection; `check` (default: true) is asked before a connection that sat
  idle `checkAfterMs` or longer is lent again; `reusable` (default: true, and `@effects()`, as a lease's `drop` calls
  it) is asked when one comes back. A false answer drops the connection.
- `PoolOptions.defaults()` (Laravel for Rust's): `maxSize` 10, `minIdle` 0, `acquireTimeoutMs` 30 s,
  `idleTimeoutMs` 10 min, `maxLifetimeMs` 30 min, `checkAfterMs` 5 s, the monotonic clock; `withMaxSize`,
  `withMinIdle`, `withAcquireTimeoutMs`, `withIdleTimeoutMs`, `withMaxLifetimeMs` (null: never), `withCheckAfterMs`
  (0: always), `withClock` (for tests).
- `ConnectionPool.create(manager, options)` opens nothing. `clone` is another handle to the same pool, which tasks
  on other threads may use (`M` must be `Share`, `C` and `E` `Send`). `await pool.get()` gives a `Lease` or a
  `PoolError`: `Timeout`, `Closed`, `Cancelled`, `Connect(e)` with the driver's error whole, `OutOfMemory`.
  `status()` gives `open`, `idle` and `waiting`; `close()` drops the idle connections and refuses later `get`s.
- `Lease`: `connection()` lends it; `discard()` drops it and frees its place; `detach()` takes it out of the pool;
  dropping the lease returns it, unless the driver says it is not reusable, it is past `maxLifetimeMs`, or the pool
  is closed.
- `maxSize(1).withMinIdle(1).withMaxLifetimeMs(null)` keeps one connection for the pool's life: an SQLite
  `:memory:` database shared by every query.

## How it works

There is no lock, so async code never blocks a thread on one. The idle connections travel through a channel of
`maxSize` places; `open` counts the connections lent, idle and being opened, and never passes `maxSize`. There is no
background task: idle connections past their idle time or lifetime are dropped when `get` finds them.

Waiting tasks are served first come, first served. Every lease holds one of `maxSize` turns; whoever has a turn takes
an idle connection or opens one. With no turn left a task joins a line, and a `get` that arrives while others are in
line joins its end, so a task that returns a connection and asks again at once does not pass those already waiting. A
turn that comes back goes to the first task in line that still waits. One call at a time serves the line: another
that finds it at work leaves it a note and goes on, so a lease's `drop` never waits. The line holds 1024 tasks; more
wait to join it, in no strict order.

## Tests

`ceesafec test` and `ceesafec test --interp`: a model driver that counts opens, checks and drops, with failures on
demand and a clock the tests move; 60 tasks on one thread and 200 on four sharing 3 or 4 connections, never more lent
or opened; the waiting order, timeouts, hand-over to a waiting task, timeouts that meet a hand-over on four threads,
failed connects and checks, expiry, `minIdle`, `discard`, `detach`, and `close`, with and without tasks in line.
`--sweep alloc` and `--sweep cancel` find no failure.
