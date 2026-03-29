import * as cdk from "aws-cdk-lib";
import * as lambda from "aws-cdk-lib/aws-lambda";
import * as nodejsLambda from "aws-cdk-lib/aws-lambda-nodejs";
import { Construct } from "constructs";
import * as nodePath from "node:path";
import { LambdaFunctionBuilder } from "./lambda-function-builder.base";
import type { Environment } from "../../types/environment";
import { PROJECT_ROOT, TS_APP_PATH } from "../../utils/constants";

export interface NodeLambdaFunctionProps {
    name: string;
    environment: Environment;
}

export class NodeLambdaFunctionBuilder extends LambdaFunctionBuilder<nodejsLambda.NodejsFunction> {
    protected _entry: string;
    protected _handler: string;
    protected _bundling?: nodejsLambda.BundlingOptions;
    protected _projectRoot: string = PROJECT_ROOT;
    protected _depsLockFilePath?: string;

    constructor(scope: Construct, id: string, props: NodeLambdaFunctionProps) {
        super(scope, id, props.name, props.environment);

        this.withHandler("handler");
        this.withEntry(this._name);
        this.withRuntime(lambda.Runtime.NODEJS_22_X);
    }

    withHandler(handler: string): this {
        this._handler = handler;
        return this;
    }

    withEntry(path: string, basePath?: string, fileName?: string): this {
        basePath = basePath ?? TS_APP_PATH;
        this._entry = nodePath.join(basePath, path, fileName ?? "index.ts");
        return this;
    }

    withBundling(bundling: nodejsLambda.BundlingOptions): this {
        this._bundling = bundling;
        return this;
    }

    withProjectRoot(projectRoot: string): this {
        this._projectRoot = projectRoot;
        return this;
    }

    withDepsLockFilePath(depsLockFilePath: string): this {
        this._depsLockFilePath = depsLockFilePath;
        return this;
    }

    build(): nodejsLambda.NodejsFunction {
        if (!this._entry) {
            throw "Expected entry to be defined.";
        }

        this._lambda = new nodejsLambda.NodejsFunction(this, `NodeLambda${this._id}`, {
            runtime: this._runtime,
            functionName: this._lambdaName,
            handler: this._handler,
            entry: this._entry,
            projectRoot: this._projectRoot,
            depsLockFilePath: this._depsLockFilePath ?? nodePath.join(TS_APP_PATH, "package-lock.json"),
            timeout: this._duration,
            memorySize: this._memorySize,
            logGroup: this._logGroup,
            environment: this._environmentVariables,
            reservedConcurrentExecutions: this._concurrency,
            architecture: lambda.Architecture.ARM_64,
            role: this._role,
            vpc: this._vpc,
            vpcSubnets: this._vpcSubnets,
            securityGroups: this._securityGroups,
            layers: this._layers,
            bundling: this._bundling,
            systemLogLevelV2: this._systemLogLevel,
            applicationLogLevelV2: this._applicationLogLevel,
            loggingFormat: this._loggingFormat,
        });

        return this._lambda;
    }
}
