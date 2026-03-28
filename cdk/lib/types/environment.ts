export type AppLanguage = "rust" | "go" | "typescript";
export type EnvironmentName = "local" | "ci" | "dev" | "qa" | "stage" | "prod";
export type LogLevel = "debug" | "info" | "warn" | "error";
export type EnvironmentRegion = "us-east-1" | "us-west-2";
export type Environment = {
    orgName: string;
    envName: EnvironmentName;
    appName: string;
    language: AppLanguage;
    region: EnvironmentRegion;
    provisionedConcurrencyEnabled: boolean;
    logLevel: LogLevel;
    domainName: string;
    zoneName: string;
};
