import * as fs from "node:fs";
import * as nodePath from "node:path";

export function loadEnvFile() {
    const envPath = nodePath.join(__dirname, "../../.env");
    if (!fs.existsSync(envPath)) return;
    const lines = fs.readFileSync(envPath, "utf-8").split("\n");
    for (const line of lines) {
        const trimmed = line.trim();
        if (!trimmed || trimmed.startsWith("#")) continue;
        const [key, ...rest] = trimmed.split("=");
        if (key && rest.length) process.env[key.trim()] = rest.join("=").trim();
    }
}
