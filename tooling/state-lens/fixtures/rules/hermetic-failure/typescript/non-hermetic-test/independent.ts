export function endpoint(): string {
  const region = process.env.DEPLOY_REGION ?? "us-east-1";
  return `https://${region}.api.example.invalid`;
}
