const Serializable = { save() { return "json"; } };
const Auditable    = { save() { return "audit-log"; } };

// SMELL: last mixin silently wins; the other save() vanishes
const model = Object.assign({}, Serializable, Auditable);
model.save();          // "audit-log" -- did you mean to lose json?

// RIGHT: name the behaviors; never let them collide
const model = { saveJson: Serializable.save, audit: Auditable.save };