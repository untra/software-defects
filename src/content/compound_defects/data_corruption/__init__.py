from importlib import import_module

RECIPE_MODULES = (
    "buffer_overflow",
    "untrusted_deserialization",
    "schema_drift",
    "stored_injection",
    "web_cache_poisoning",
    "mojibake",
    "unframed_stream",
    "stack_smash",
    "nan_shared_aggregate",
    "type_confusion_corruption",
    "torn_write",
    "cross_session_contamination",
    "unchecked_sentinel_corruption",
    "retained_replay_position",
    "lossy_coercion_ledger",
    "signedness_poisons_aggregate",
)

LESSON = {
    "slug": "data-corruption",
    "color_primary": "C27BA0",
    "color_secondary": "E0B6CF",
    "color_deep": "8E5572",
    "name": "Data Corruption",
    "tagline": "shared × unstructured — bad data written permanently, and it spreads",
    "essence": "Unvalidated data crossing a shared boundary persists and propagates, so the damage is permanent and reaches other actors.",
    "description": "When data without a contract is written across a shared boundary -- memory, a wire, a store -- the badness is durable: it overwrites, exposes, or poisons what others read. The hallmark: permanent damage and information exposure.",
    "categories": [
        {"slug": "memory-corruption", "name": "Memory Corruption",
         "core": "Memory-level positioning gone wrong — structural destruction and boundary smashes.",
         "members": ["buffer-overflow", "stack-smash", "type-confusion-corruption", "torn-write", "unchecked-sentinel-corruption"]},
        {"slug": "semantic-corruption", "name": "Semantic Corruption",
         "core": "Logical poisoning, encoding failures, and mismatched representations.",
         "members": ["retained-replay-position", "nan-shared-aggregate", "mojibake", "unframed-stream", "lossy-coercion-ledger", "signedness-poisons-aggregate"]},
        {"slug": "representational-corruption", "name": "Representational Corruption",
         "core": "Session bleed and schema drift across boundaries.",
         "members": ["cross-session-contamination", "schema-drift", "stored-injection", "untrusted-deserialization", "web-cache-poisoning"]},
    ],
    "examples": [import_module(f".{name}", __package__).RECIPE for name in RECIPE_MODULES],
}
