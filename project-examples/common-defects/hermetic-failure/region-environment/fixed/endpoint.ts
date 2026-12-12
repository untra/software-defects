export type Environment = Readonly<Record<string, string | undefined>>;

export function endpoint(environment: Environment): string {
  const region = environment.DEPLOY_REGION ?? "us-east-1";
  return `https://${region}.api.example.invalid`;
}
