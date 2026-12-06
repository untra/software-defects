// SMELL: a half-built object escapes before it's fully set up
function makeUser(req) {
  const u = {};
  u.name = req.name;
  save(u);                 // saved with role === undefined
  u.role = "member";       // too late -- the saved copy is broken
  return u;
}

// RIGHT: build the whole value, then let it escape
function makeUser(req) {
  return { name: req.name, role: "member" };   // fully initialized
}