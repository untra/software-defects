const { downloadAndUnzipVSCode } = require('@vscode/test-electron');

async function downloadVSCode(version, attempts = 4) {
  let lastError;
  for (let attempt = 1; attempt <= attempts; attempt++) {
    try {
      return await downloadAndUnzipVSCode(version);
    } catch (error) {
      lastError = error;
      if (attempt === attempts) break;
      const delayMs = 2000 * (2 ** (attempt - 1));
      console.error(`downloadAndUnzipVSCode(${version}) attempt ${attempt}/${attempts} failed (${error.code || error.message}); retrying in ${delayMs}ms...`);
      await new Promise(resolve => setTimeout(resolve, delayMs));
    }
  }
  throw lastError;
}

module.exports = { downloadVSCode };
