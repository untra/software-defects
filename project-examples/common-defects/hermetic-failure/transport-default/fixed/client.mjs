export async function status(transport) {
  const response = await transport("https://example.invalid/status");
  return response.text();
}
