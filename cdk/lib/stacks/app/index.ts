import * as cdk from "aws-cdk-lib";
import * as lambda from "aws-cdk-lib/aws-lambda";
import * as nodejsLambda from "aws-cdk-lib/aws-lambda-nodejs";
import * as s3deploy from "aws-cdk-lib/aws-s3-deployment";
import * as fs from "node:fs";
import * as nodePath from "node:path";
import { Construct } from "constructs";
import { getNamePrefixed } from "../../utils/prefix";
import { RustLambdaFunctionBuilder } from "../../constructs/lambda/rust-lambda-function-builder";
import { GoLambdaFunctionBuilder } from "../../constructs/lambda/go-lambda-function-builder";
import { NodeLambdaFunctionBuilder } from "../../constructs/lambda/node-lambda-function-builder";
import { Environment } from "../../types/environment";
import { SHARED_PATH, TS_APP_PATH } from "../../utils/constants";

export interface AppStackProps extends cdk.StackProps {
    environment: Environment;
}

export class AppStack extends cdk.Stack {
    constructor(scope: Construct, id: string, props: AppStackProps) {
        super(scope, id, props);

        const { environment } = props;

        /**
         * Settings
         */
        const fullDomainName = `${environment.domainName}.${environment.zoneName}`;
        const removalPolicy =
            environment.envName === "prod"
                ? cdk.RemovalPolicy.RETAIN_ON_UPDATE_OR_DELETE
                : cdk.RemovalPolicy.DESTROY;
        const deletionProtection = environment.envName === "prod";

        /**
         * Route53
         */
        const hostedZone = cdk.aws_route53.HostedZone.fromLookup(
            this,
            "HostedZone",
            {
                domainName: environment.zoneName,
            },
        );

        const skipCognitoDomain =
            this.node.tryGetContext("skipCognitoDomain") === "true";

        /**
         * Certificate
         */
        const certificate = new cdk.aws_certificatemanager.Certificate(
            this,
            "Certificate",
            {
                domainName: fullDomainName,
                subjectAlternativeNames: [`auth.${fullDomainName}`],
                validation:
                    cdk.aws_certificatemanager.CertificateValidation.fromDns(
                        hostedZone,
                    ),
            },
        );

        /**
         * Cognito User Pool
         */
        const cognitoUserPool = new cdk.aws_cognito.UserPool(this, "UserPool", {
            userPoolName: getNamePrefixed("user-pool", environment),
            selfSignUpEnabled: false,
            signInCaseSensitive: false,
            featurePlan: cdk.aws_cognito.FeaturePlan.ESSENTIALS,
            userVerification: {
                emailStyle: cdk.aws_cognito.VerificationEmailStyle.CODE,
                emailSubject: "Your access code",
                emailBody: fs.readFileSync(
                    nodePath.join(SHARED_PATH, "emails", "verification.html"),
                    "utf-8",
                ),
            },
            userInvitation: {
                emailSubject: "You've been invited",
                emailBody: fs.readFileSync(
                    nodePath.join(SHARED_PATH, "emails", "invitation.html"),
                    "utf-8",
                ),
                smsMessage:
                    "Hello {username}, your temporary code is {####}",
            },
            signInAliases: {
                email: true,
                preferredUsername: true,
                username: true,
            },
            autoVerify: {
                email: true,
            },
            signInPolicy: {
                allowedFirstAuthFactors: {
                    password: true,
                    emailOtp: true,
                    passkey: true,
                },
            },
            accountRecovery:
                cdk.aws_cognito.AccountRecovery.PHONE_WITHOUT_MFA_AND_EMAIL,
            passwordPolicy: {
                minLength: 8,
                requireLowercase: true,
                requireUppercase: true,
                requireDigits: true,
                requireSymbols: true,
            },
            keepOriginal: {
                email: true,
            },
            mfa: cdk.aws_cognito.Mfa.OPTIONAL,
            mfaSecondFactor: {
                email: false,
                sms: false,
                otp: true,
            },
            passkeyRelyingPartyId: `auth.${fullDomainName}`,
            passkeyUserVerification:
                cdk.aws_cognito.PasskeyUserVerification.REQUIRED,
            deletionProtection,
            removalPolicy,
        });

        let cognitoDomain: cdk.aws_cognito.UserPoolDomain | undefined;
        if (!skipCognitoDomain) {
            cognitoDomain = cognitoUserPool.addDomain("CognitoCustomDomain", {
                customDomain: {
                    domainName: `auth.${fullDomainName}`,
                    certificate,
                },
                managedLoginVersion:
                    cdk.aws_cognito.ManagedLoginVersion.NEWER_MANAGED_LOGIN,
            });

            new cdk.aws_route53.ARecord(this, "AuthDomainAliasRecord", {
                zone: hostedZone,
                recordName: `auth.${fullDomainName}`,
                target: cdk.aws_route53.RecordTarget.fromAlias(
                    new cdk.aws_route53_targets.UserPoolDomainTarget(
                        cognitoDomain,
                    ),
                ),
            });
        }

        const cognitoUserPoolClient = cognitoUserPool.addClient(
            "CognitoWebsiteClient",
            {
                userPoolClientName: getNamePrefixed(
                    "website-client",
                    environment,
                ),
                generateSecret: true,
                authFlows: {
                    userSrp: true,
                    user: true,
                    custom: true,
                },
                supportedIdentityProviders: [
                    cdk.aws_cognito.UserPoolClientIdentityProvider.COGNITO,
                ],
                oAuth: {
                    flows: { authorizationCodeGrant: true },
                    scopes: [
                        cdk.aws_cognito.OAuthScope.OPENID,
                        cdk.aws_cognito.OAuthScope.EMAIL,
                        cdk.aws_cognito.OAuthScope.PROFILE,
                    ],
                    callbackUrls: [
                        `https://${fullDomainName}/auth/callback`,
                        "http://localhost:5173/auth/callback",
                    ],
                    logoutUrls: [
                        `https://${fullDomainName}`,
                        "http://localhost:5173",
                    ],
                },
                accessTokenValidity: cdk.Duration.hours(1),
                refreshTokenValidity: cdk.Duration.days(30),
                idTokenValidity: cdk.Duration.hours(1),
                preventUserExistenceErrors: true,
            },
        );

        cognitoUserPoolClient.applyRemovalPolicy(removalPolicy);

        if (!skipCognitoDomain) {
            new cdk.aws_cognito.CfnManagedLoginBranding(
                this,
                "CognitoManagedLoginBranding",
                {
                    userPoolId: cognitoUserPool.userPoolId,
                    clientId: cognitoUserPoolClient.userPoolClientId,
                    returnMergedResources: false,
                    settings: JSON.parse(
                        fs.readFileSync(
                            nodePath.join(
                                SHARED_PATH,
                                "cognito",
                                "managed-login-settings.json",
                            ),
                            "utf-8",
                        ),
                    ),
                    assets: [
                        {
                            category: "FORM_LOGO",
                            colorMode: "LIGHT",
                            extension: "SVG",
                            bytes: fs.readFileSync(
                                nodePath.join(SHARED_PATH, "cognito", "logo.svg"),
                                "base64",
                            ),
                        },
                    ],
                },
            );
        }

        /**
         * S3 Assets Bucket
         */
        const assetsBucket = new cdk.aws_s3.Bucket(this, "AssetsBucket", {
            bucketName: getNamePrefixed("assets-bucket", environment),
            removalPolicy,
            autoDeleteObjects: environment.envName !== "prod",
            accessControl: cdk.aws_s3.BucketAccessControl.PRIVATE,
            publicReadAccess: false,
            blockPublicAccess: cdk.aws_s3.BlockPublicAccess.BLOCK_ALL,
            objectOwnership: cdk.aws_s3.ObjectOwnership.BUCKET_OWNER_ENFORCED,
            enforceSSL: true,
        });

        /**
         * Media Bucket (private, presigned PUT/GET via Lambda)
         */
        const mediaBucket = new cdk.aws_s3.Bucket(this, "MediaBucket", {
            bucketName: getNamePrefixed("media-bucket", environment),
            removalPolicy,
            autoDeleteObjects: environment.envName !== "prod",
            publicReadAccess: false,
            blockPublicAccess: cdk.aws_s3.BlockPublicAccess.BLOCK_ALL,
            accessControl: cdk.aws_s3.BucketAccessControl.PRIVATE,
            objectOwnership: cdk.aws_s3.ObjectOwnership.BUCKET_OWNER_ENFORCED,
            enforceSSL: true,
            encryption: cdk.aws_s3.BucketEncryption.S3_MANAGED,
            versioned: false,
            cors: [
                {
                    allowedHeaders: ["Content-Type"],
                    allowedMethods: [cdk.aws_s3.HttpMethods.PUT],
                    allowedOrigins: [
                        `https://${fullDomainName}`,
                        "http://localhost:5173",
                    ],
                    maxAge: 3000,
                },
            ],
            lifecycleRules: [
                { abortIncompleteMultipartUploadAfter: cdk.Duration.days(7) },
            ],
        });

        /**
         * AWS Lambda Web Adapter Layer (for Rust and Go)
         */
        const awsLambdaWebAdapterLayerArn = `arn:aws:lambda:${this.region}:753240598075:layer:LambdaAdapterLayerArm64:25`;
        const awsLambdaWebAdapterLayer =
            cdk.aws_lambda.LayerVersion.fromLayerVersionArn(
                this,
                "LambdaWebAdapterLayer",
                awsLambdaWebAdapterLayerArn,
            );

        /**
         * DB Secret
         */
        const dbSecret = new cdk.aws_secretsmanager.Secret(this, "DbSecret", {
            secretName: getNamePrefixed("db-secret", environment),
            description: "Database credentials",
            secretStringValue: cdk.SecretValue.unsafePlainText(
                JSON.stringify({
                    db_url: "placeholder",
                    db_token: "placeholder",
                }),
            ),
            removalPolicy,
        });

        /**
         * Website Lambda - Language-specific builder
         */
        let appLambda: cdk.aws_lambda.IFunction;

        const commonEnvVars = {
            COGNITO_USER_POOL_ID: cognitoUserPool.userPoolId,
            COGNITO_CLIENT_ID: cognitoUserPoolClient.userPoolClientId,
            COGNITO_CLIENT_SECRET:
                cognitoUserPoolClient.userPoolClientSecret.unsafeUnwrap(),
            COGNITO_DOMAIN: cognitoDomain
                ? cognitoDomain.baseUrl()
                : `https://auth.${fullDomainName}`,
            COGNITO_REDIRECT_URI: `https://${fullDomainName}/auth/callback`,
            COGNITO_LOGOUT_URI: `https://${fullDomainName}`,
            COGNITO_REGION: this.region,
            DB_SECRET_NAME: dbSecret.secretName,
            MEDIA_BUCKET_NAME: mediaBucket.bucketName,
            LOG_LEVEL: environment.logLevel,
            APP_ENV: environment.envName,
        };

        switch (environment.language) {
            case "rust":
                appLambda = new RustLambdaFunctionBuilder(
                    this,
                    "AppLambda",
                    {
                        name: "app",
                        environment,
                    },
                )
                    .withLogGroup()
                    .withManifest("packages/website")
                    .withBinaryName("website")
                    .withSecret(dbSecret, "DB_SECRET_NAME")
                    .withBucket(mediaBucket, "MEDIA_BUCKET_NAME")
                    .withDuration(cdk.Duration.seconds(30))
                    .withMemorySize(512)
                    .withEnvironmentVariables({
                        ...commonEnvVars,
                        RUST_LOG: environment.logLevel,
                        RUST_BACKTRACE: "1",
                        AWS_LAMBDA_EXEC_WRAPPER: "/opt/bootstrap",
                        AWS_LWA_READINESS_CHECK_PORT: "5173",
                        AWS_LWA_PORT: "5173",
                    })
                    .withLayers([awsLambdaWebAdapterLayer])
                    .attachInlinePolicy(
                        new cdk.aws_iam.Policy(this, "AppLambdaCognitoPolicy", {
                            policyName: "AppLambdaCognitoPolicy",
                            statements: [
                                new cdk.aws_iam.PolicyStatement({
                                    actions: ["cognito-idp:DescribeUserPoolClient"],
                                    resources: [
                                        `arn:aws:cognito-idp:${this.region}:${this.account}:userpool/${cognitoUserPool.userPoolId}`,
                                    ],
                                }),
                            ],
                        }),
                    )
                    .build();
                break;

            case "go":
                appLambda = new GoLambdaFunctionBuilder(
                    this,
                    "AppLambda",
                    {
                        name: "app",
                        environment,
                    },
                )
                    .withLogGroup()
                    .withEntry("cmd/server")
                    .withModuleDir("")
                    .withBundling({
                        forcedDockerBundling: true,
                        cgoEnabled: true,
                        // Custom image with gcc-aarch64-linux-gnu pre-installed for arm64 CGO cross-compilation
                        dockerImage: cdk.DockerImage.fromBuild(
                            nodePath.join(__dirname, "..", "..", "constructs", "lambda"),
                            { file: "go-bundling.Dockerfile" },
                        ),
                        environment: {
                            CGO_ENABLED: "1",
                            GOOS: "linux",
                            GOARCH: "arm64",
                            CC: "gcc",
                        },
                    })
                    .withRuntime(lambda.Runtime.PROVIDED_AL2023)
                    .withSecret(dbSecret, "DB_SECRET_NAME")
                    .withBucket(mediaBucket, "MEDIA_BUCKET_NAME")
                    .withDuration(cdk.Duration.seconds(30))
                    .withMemorySize(512)
                    .withEnvironmentVariables({
                        ...commonEnvVars,
                        AWS_LAMBDA_EXEC_WRAPPER: "/opt/bootstrap",
                        AWS_LWA_READINESS_CHECK_PORT: "5173",
                        AWS_LWA_PORT: "5173",
                    })
                    .withLayers([awsLambdaWebAdapterLayer])
                    .attachInlinePolicy(
                        new cdk.aws_iam.Policy(this, "AppLambdaCognitoPolicy", {
                            policyName: "AppLambdaCognitoPolicy",
                            statements: [
                                new cdk.aws_iam.PolicyStatement({
                                    actions: ["cognito-idp:DescribeUserPoolClient"],
                                    resources: [
                                        `arn:aws:cognito-idp:${this.region}:${this.account}:userpool/${cognitoUserPool.userPoolId}`,
                                    ],
                                }),
                            ],
                        }),
                    )
                    .build();
                break;

            case "typescript":
                appLambda = new NodeLambdaFunctionBuilder(
                    this,
                    "AppLambda",
                    {
                        name: "app",
                        environment,
                    },
                )
                    .withLogGroup()
                    .withEntry("src", undefined, "index.tsx")
                    .withHandler("handler")
                    .withBundling({
                        format: nodejsLambda.OutputFormat.ESM,
                        mainFields: ["module", "main"],
                        banner:
                            'import { createRequire } from "module"; const require = createRequire(import.meta.url);',
                        tsconfig: nodePath.join(TS_APP_PATH, "tsconfig.json"),
                        // Mark @libsql/client as external (esbuild prefix-matches all subpaths
                        // including /web). Install the package in afterBundling so the pure-JS
                        // web client is available at runtime. No Docker needed.
                        externalModules: ["@libsql/client"],
                        commandHooks: {
                            beforeBundling: () => [],
                            beforeInstall: () => [],
                            afterBundling: (
                                _inputDir: string,
                                outputDir: string,
                            ) => [
                                `cd "${outputDir}" && npm init -y --silent 2>/dev/null && npm install @libsql/client --omit=dev --no-package-lock`,
                            ],
                        },
                    })
                    .withSecret(dbSecret, "DB_SECRET_NAME")
                    .withBucket(mediaBucket, "MEDIA_BUCKET_NAME")
                    .withDuration(cdk.Duration.seconds(30))
                    .withMemorySize(512)
                    .withEnvironmentVariables({
                        ...commonEnvVars,
                        PORT: "5173",
                    })
                    .attachInlinePolicy(
                        new cdk.aws_iam.Policy(this, "AppLambdaCognitoPolicy", {
                            policyName: "AppLambdaCognitoPolicy",
                            statements: [
                                new cdk.aws_iam.PolicyStatement({
                                    actions: ["cognito-idp:DescribeUserPoolClient"],
                                    resources: [
                                        `arn:aws:cognito-idp:${this.region}:${this.account}:userpool/${cognitoUserPool.userPoolId}`,
                                    ],
                                }),
                            ],
                        }),
                    )
                    .build();
                break;

            default:
                throw new Error(`Unsupported language: ${environment.language}`);
        }

        const appLambdaFunctionUrl = appLambda.addFunctionUrl({
            authType: cdk.aws_lambda.FunctionUrlAuthType.NONE,
        });

        /**
         * CloudFront Distribution
         */
        const distribution = new cdk.aws_cloudfront.Distribution(
            this,
            "Distribution",
            {
                certificate,
                domainNames: [fullDomainName],
                priceClass: cdk.aws_cloudfront.PriceClass.PRICE_CLASS_100,
                defaultBehavior: {
                    origin: new cdk.aws_cloudfront_origins.FunctionUrlOrigin(
                        appLambdaFunctionUrl,
                    ),
                    viewerProtocolPolicy:
                        cdk.aws_cloudfront.ViewerProtocolPolicy
                            .REDIRECT_TO_HTTPS,
                    cachePolicy:
                        cdk.aws_cloudfront.CachePolicy.CACHING_DISABLED,
                    originRequestPolicy:
                        cdk.aws_cloudfront.OriginRequestPolicy
                            .ALL_VIEWER_EXCEPT_HOST_HEADER,
                    allowedMethods: cdk.aws_cloudfront.AllowedMethods.ALLOW_ALL,
                },
                additionalBehaviors: {
                    "/assets/*": {
                        origin: cdk.aws_cloudfront_origins.S3BucketOrigin.withOriginAccessControl(
                            assetsBucket,
                        ),
                        cachePolicy:
                            cdk.aws_cloudfront.CachePolicy.CACHING_OPTIMIZED,
                        viewerProtocolPolicy:
                            cdk.aws_cloudfront.ViewerProtocolPolicy
                                .REDIRECT_TO_HTTPS,
                    },
                },
            },
        );

        new cdk.aws_route53.ARecord(this, "ARecord", {
            zone: hostedZone,
            recordName: `${environment.domainName}.${environment.zoneName}`,
            target: cdk.aws_route53.RecordTarget.fromAlias(
                new cdk.aws_route53_targets.CloudFrontTarget(distribution),
            ),
        });

        /**
         * S3 Asset Deployment
         */
        const assetsPath = nodePath.join(SHARED_PATH, "assets");
        if (fs.existsSync(assetsPath)) {
            new s3deploy.BucketDeployment(this, "AssetsDeployment", {
                sources: [s3deploy.Source.asset(assetsPath)],
                distribution,
                distributionPaths: ["/assets/*"],
                destinationBucket: assetsBucket,
                destinationKeyPrefix: "assets",
                prune: true,
            });
        }

        /**
         * Stack Exports
         */
        new cdk.CfnOutput(this, "ExportAppLambdaUrl", {
            exportName: getNamePrefixed("app-lambda-url", environment),
            value: appLambdaFunctionUrl.url,
        });

        new cdk.CfnOutput(this, "ExportDistributionDomainName", {
            exportName: getNamePrefixed(
                "distribution-domain-name",
                environment,
            ),
            value: distribution.domainName,
        });

        new cdk.CfnOutput(this, "ExportCognitoUserPoolId", {
            exportName: getNamePrefixed("cognito-user-pool-id", environment),
            value: cognitoUserPool.userPoolId,
        });

        new cdk.CfnOutput(this, "ExportCognitoClientId", {
            exportName: getNamePrefixed("cognito-client-id", environment),
            value: cognitoUserPoolClient.userPoolClientId,
        });

        if (cognitoDomain) {
            new cdk.CfnOutput(this, "ExportCognitoDomainName", {
                exportName: getNamePrefixed("cognito-domain-name", environment),
                value: cognitoDomain.domainName,
            });
        }
    }
}
