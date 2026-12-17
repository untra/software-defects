export async function status() {
  const response = await fetch("https://example.invalid/status");
  return response.text();
}
