use std::{hint::black_box, sync::Arc, time::Instant};

use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    guild::ApiGuild,
    user::ApiUser,
};
use oxicord_cache::{CacheModel, CacheModels, InMemoryCache};
use oxicord_snowflake::GuildId;
use tokio::{runtime::Builder, task::JoinSet};

struct BenchGuild {
    id: GuildId,
    name: String,
}

impl CacheModel for BenchGuild {
    type Id = GuildId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiGuild> for BenchGuild {
    fn from(guild: ApiGuild) -> Self {
        Self {
            id: guild.id,
            name: guild.name,
        }
    }
}

struct BenchModels;

impl CacheModels for BenchModels {
    type Guild = BenchGuild;
    type Channel = ApiChannel;
    type User = ApiUser;
    type Message = ApiMessage;
}

// `cargo bench -p oxicord_cache --bench cache_scale -- 1000000 4`
fn main() {
    let entries = std::env::args()
        .nth(1)
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(1_000_000);
    let workers = std::env::args()
        .nth(2)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
        .max(1);
    let runtime = Builder::new_multi_thread()
        .worker_threads(workers)
        .enable_all()
        .build()
        .expect("create benchmark runtime");

    runtime.block_on(async move {
        let cache = Arc::new(InMemoryCache::<BenchModels>::new());
        let started = Instant::now();
        let mut tasks = JoinSet::new();
        for worker in 0..workers {
            let cache = Arc::clone(&cache);
            tasks.spawn(async move {
                for id in (worker as u64..entries).step_by(workers) {
                    cache
                        .guilds()
                        .insert(BenchGuild {
                            id: GuildId::new(id),
                            name: format!("guild-{id}"),
                        })
                        .await
                        .expect("in-memory insertion");
                }
            });
        }
        while let Some(result) = tasks.join_next().await {
            result.expect("insertion task");
        }
        let insert_elapsed = started.elapsed();

        let started = Instant::now();
        for worker in 0..workers {
            let cache = Arc::clone(&cache);
            tasks.spawn(async move {
                for id in (worker as u64..entries).step_by(workers) {
                    let value = cache
                        .guilds()
                        .get(GuildId::new(id))
                        .await
                        .expect("in-memory lookup");
                    if let Some(value) = value {
                        black_box((value.id, value.name.len()));
                    }
                }
            });
        }
        while let Some(result) = tasks.join_next().await {
            result.expect("lookup task");
        }
        let lookup_elapsed = started.elapsed();

        let stats = cache.stats().await.expect("in-memory statistics").unwrap();
        println!("entries={entries} workers={workers}");
        println!(
            "insert: {:.0} ops/s ({:.3}s)",
            entries as f64 / insert_elapsed.as_secs_f64(),
            insert_elapsed.as_secs_f64()
        );
        println!(
            "lookup: {:.0} ops/s ({:.3}s)",
            entries as f64 / lookup_elapsed.as_secs_f64(),
            lookup_elapsed.as_secs_f64()
        );
        println!(
            "cached guilds={} expiry_records={}",
            stats.guilds, stats.pending_expiry_records
        );
    });
}
