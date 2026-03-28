import * as nodePath from "node:path";

// Base paths relative to cdk/lib/utils/
export const PROJECT_ROOT = nodePath.join(__dirname, "../../..");
export const SHARED_PATH = nodePath.join(PROJECT_ROOT, "shared");
export const RUST_APP_PATH = nodePath.join(PROJECT_ROOT, "rust");
export const GO_APP_PATH = nodePath.join(PROJECT_ROOT, "go");
export const TS_APP_PATH = nodePath.join(PROJECT_ROOT, "typescript");
