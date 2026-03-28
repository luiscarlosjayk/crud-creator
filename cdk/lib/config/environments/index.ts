import type { Environment } from "../../types/environment";

export function getEnvironment(): Environment {
    const envName = process.env.DEPLOY_ENV || "dev";
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    return require(`./${envName}`).default;
}
