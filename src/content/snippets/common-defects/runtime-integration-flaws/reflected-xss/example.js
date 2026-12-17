// SMELL: user input echoed into HTML unescaped
app.get("/hi", (req, res) =>
  res.send(`<h1>Hello ${req.query.name}</h1>`));   // name = <script>...

// RIGHT: escape on output (or use an auto-escaping template engine)
app.get("/hi", (req, res) =>
  res.send(`<h1>Hello ${escapeHtml(req.query.name)}</h1>`));