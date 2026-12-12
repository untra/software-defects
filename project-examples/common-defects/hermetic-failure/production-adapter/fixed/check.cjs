try {
  console.log(require("./app.cjs").status());
} catch (error) {
  if (error.code !== "MODULE_NOT_FOUND" || !error.message.startsWith("Cannot find module 'test-adapter'")) throw error;
  console.log("missing test-adapter");
}
