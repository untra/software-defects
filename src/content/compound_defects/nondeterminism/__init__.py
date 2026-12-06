from importlib import import_module

RECIPE_MODULES = (
    "toctou_race",
    "lost_update",
    "stale_cache_heisenbug",
    "out_of_order_async",
    "concurrent_modification",
    "predictable_id_collision",
    "use_after_free",
    "concurrent_singleton",
    "pooled_resource_heisenbug",
    "temp_file_race",
    "pool_exhaustion_heisenbug",
    "lazy_init_visibility_race",
    "hash_order_divergence",
    "stale_replica_read",
    "dispatch_order_divergence",
)

LESSON = {
    "slug": "nondeterminism",
    "color_primary": "FFE599",
    "color_secondary": "FFF2CC",
    "color_deep": "BF9000",
    "name": "Nondeterminism",
    "tagline": "mutated × shared — the answer changes between runs",
    "essence": "A value that varies, observed across actors without synchronization, lets timing pick the result instead of your code.",
    "description": "When an entropy source from mutated state meets an observation gap from shared state, the outcome depends on interleaving, not logic. The hallmark: you cannot reproduce it on demand.",
    "categories": [
        {"slug": "temporal-interleaving", "name": "Temporal Interleaving",
         "core": "The schedule, not the logic, picks the result.",
         "members": ["toctou-race", "lost-update", "out-of-order-async", "concurrent-modification", "pool-exhaustion-heisenbug"]},
        {"slug": "observational-staleness", "name": "Observational Staleness",
         "core": "You act on a value that has already moved.",
         "members": ["stale-cache-heisenbug", "use-after-free", "pooled-resource-heisenbug", "lazy-init-visibility-race", "stale-replica-read"]},
        {"slug": "entropic-divergence", "name": "Entropic Divergence",
         "core": "A hidden random or identity source makes runs differ.",
         "members": ["predictable-id-collision", "temp-file-race", "concurrent-singleton", "hash-order-divergence", "dispatch-order-divergence"]},
    ],
    "examples": [import_module(f".{name}", __package__).RECIPE for name in RECIPE_MODULES],
}
