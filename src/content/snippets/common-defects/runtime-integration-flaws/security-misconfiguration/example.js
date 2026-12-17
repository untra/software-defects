// SMELL: debug errors and wildcard CORS shipped to production
app.use(errorhandler());              // leaks stack traces to clients
app.use(cors({ origin: "*" }));       // any site can call your API

// RIGHT: prod-safe errors; lock the origin
if (PROD) app.use(genericErrorPage());
app.use(cors({ origin: ["https://app.example.com"] }));