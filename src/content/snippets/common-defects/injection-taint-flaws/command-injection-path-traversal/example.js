// SMELL: user input handed straight to a shell
exec(`convert ${userFile} out.png`);   // userFile = "x; rm -rf /"

// RIGHT: no shell; pass arguments as an array
execFile("convert", [userFile, "out.png"]);