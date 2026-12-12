// SMELL: caret ranges float to whatever published last
"dependencies": { "left-pad": "^1.0.0" }   // 1.0.0? 1.9.3? who knows

// RIGHT: commit the lockfile so installs are byte-identical
// package-lock.json / yarn.lock pins the entire tree.
// CI: `npm ci` (not `npm install`) installs exactly the lock.