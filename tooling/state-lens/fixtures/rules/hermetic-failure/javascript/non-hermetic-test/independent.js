async function status() {
  const response = await fetch("https://status.example.invalid/health");
  return response.text();
}

module.exports = { status };
