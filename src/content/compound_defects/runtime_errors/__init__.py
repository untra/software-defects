from importlib import import_module

RECIPE_MODULES = (
    "null_dereference",
    "type_confusion",
    "integration_crash",
    "off_by_one_crash",
    "divide_by_zero_empty",
    "stale_api_upgrade",
    "quadratic_blowup",
    "shape_drift",
    "nan_poisons_consumer",
    "aliased_default_type_confusion",
    "deserialized_type_confusion",
    "config_drift_crash",
    "integer_overflow_buffer",
    "unexpected_type_element",
    "schema_drift_on_load",
)

LESSON = {
    "slug": "runtime-errors",
    "color_primary": "9FC5E8",
    "color_secondary": "CFE2F3",
    "color_deep": "3D85C6",
    "name": "Runtime Errors",
    "tagline": "mutated × unstructured — blows up live on input you didn't expect",
    "essence": "Unvalidated input written into program state becomes an illegal value, and the program throws the moment it is used.",
    "description": "A chain: unstructured input with no contract is mutated into state the code has no handler for, then crashes downstream. The hallmark: it works in dev and explodes on the first unexpected input, live.",
    "categories": [
        {"slug": "structural-invalidation", "name": "Structural Invalidation",
         "core": "The data shape is wrong — types drift, properties vanish, slots stay uninitialized.",
         "members": ["null-dereference", "type-confusion", "shape-drift", "aliased-default-type-confusion", "unexpected-type-element"]},
        {"slug": "computational-exhaustion", "name": "Computational Exhaustion",
         "core": "The math or scale is broken — loops run away, indexes overrun, formulas hit a wall.",
         "members": ["off-by-one-crash", "divide-by-zero-empty", "quadratic-blowup", "nan-poisons-consumer", "integer-overflow-buffer"]},
        {"slug": "architectural-drift", "name": "Architectural Drift",
         "core": "The contract is severed — an external API, library, or payload no longer matches.",
         "members": ["integration-crash", "stale-api-upgrade", "deserialized-type-confusion", "config-drift-crash", "schema-drift-on-load"]},
    ],
    "examples": [import_module(f".{name}", __package__).RECIPE for name in RECIPE_MODULES],
}
