// SMELL: `let` can be rebound after a callback captures it
let config = loadConfig();
schedule(() => save(config));   // captures the BINDING, not the value
config = reloadConfig();        // the callback will now see this one

// RIGHT: a fresh const per value; nothing can rebind it
const config = loadConfig();
schedule(() => save(config));   // this exact config, always