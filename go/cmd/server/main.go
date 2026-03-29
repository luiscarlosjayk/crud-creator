package main

import (
	"context"
	"encoding/json"
	"flag"
	"fmt"
	"log/slog"
	"net/http"
	"os"

	"github.com/aws/aws-sdk-go-v2/config"
	"github.com/aws/aws-sdk-go-v2/service/secretsmanager"
	"github.com/crud-creator/go/internal/appctx"
	"github.com/crud-creator/go/internal/auth"
	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/server"
	"github.com/joho/godotenv"
)

func main() {
	// Load .env in local mode
	env := os.Getenv("APP_ENV")
	if env == "" {
		env = "local"
	}

	if env == "local" {
		if err := godotenv.Load(); err != nil && !os.IsNotExist(err) {
			slog.Error("failed to load .env", "error", err)
		}
	}

	// Setup logging
	logLevel := slog.LevelInfo
	if os.Getenv("LOG_LEVEL") == "debug" {
		logLevel = slog.LevelDebug
	}

	handler := slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{
		Level: logLevel,
	})
	slog.SetDefault(slog.New(handler))

	// Parse command-line flags
	port := flag.String("port", "5173", "port to listen on")
	flag.Parse()

	if p := os.Getenv("PORT"); p != "" {
		*port = p
	}

	ctx := context.Background()

	// Initialize database
	dbURL, dbToken, err := resolveDBCredentials(ctx, env)
	if err != nil {
		slog.Error("failed to resolve DB credentials", "error", err)
		os.Exit(1)
	}

	conn, err := db.OpenConnection(ctx, dbURL, dbToken)
	if err != nil {
		slog.Error("failed to connect to database", "error", err)
		os.Exit(1)
	}
	defer conn.Close()

	// Create repository
	repo := db.NewRepository(conn)

	// Initialize schema and migrations
	if err := repo.InitSchema(ctx); err != nil {
		slog.Error("failed to initialize schema", "error", err)
		os.Exit(1)
	}

	// Setup Cognito
	cognitoSettings, err := auth.NewCognitoSettings(
		os.Getenv("COGNITO_REGION"),
		os.Getenv("COGNITO_USER_POOL_ID"),
		os.Getenv("COGNITO_DOMAIN"),
		os.Getenv("COGNITO_CLIENT_ID"),
		os.Getenv("COGNITO_CLIENT_SECRET"),
		os.Getenv("COGNITO_REDIRECT_URI"),
		os.Getenv("COGNITO_LOGOUT_URI"),
	)
	if err != nil {
		authDisabled := os.Getenv("AUTH_DISABLED") == "true" || os.Getenv("AUTH_DISABLED") == "1"
		if authDisabled {
			slog.Warn("failed to setup cognito (auth disabled)", "error", err)
			cognitoSettings = &auth.CognitoSettings{}
		} else {
			slog.Error("failed to setup cognito", "error", err)
			os.Exit(1)
		}
	}

	// Pre-warm JWKS cache
	if err := cognitoSettings.WarmJwksCache(ctx); err != nil {
		authDisabled := os.Getenv("AUTH_DISABLED") == "true" || os.Getenv("AUTH_DISABLED") == "1"
		if authDisabled {
			slog.Debug("failed to warm JWKS cache (auth disabled)", "error", err)
		} else {
			slog.Warn("failed to warm JWKS cache", "error", err)
		}
	}

	// Create app state
	appState := &appctx.AppState{
		Repository:      repo,
		CognitoSettings: cognitoSettings,
		Environment:     appctx.ParseEnvironment(env),
	}

	// Create router
	router := server.NewRouter(appState)

	// Listen
	addr := ":" + *port
	slog.Info("starting server", "addr", addr, "env", env)

	if err := http.ListenAndServe(addr, router); err != nil {
		slog.Error("server error", "error", err)
		os.Exit(1)
	}
}

// resolveDBCredentials returns DB URL and token based on environment
func resolveDBCredentials(ctx context.Context, env string) (string, string, error) {
	environment := appctx.ParseEnvironment(env)

	if environment.IsLocal() {
		// Local development: use local SQLite file
		dbURL := os.Getenv("DATABASE_URL")
		if dbURL == "" {
			dbURL = "file:./app.db"
		}
		return dbURL, os.Getenv("TURSO_API_TOKEN"), nil
	}

	// Lambda/deployed: read credentials from Secrets Manager
	secretName := os.Getenv("DB_SECRET_NAME")
	if secretName == "" {
		return "", "", fmt.Errorf("DB_SECRET_NAME must be set in deployed environments")
	}

	slog.Info("Reading DB credentials from Secrets Manager", "secret", secretName)

	cfg, err := config.LoadDefaultConfig(ctx)
	if err != nil {
		return "", "", fmt.Errorf("failed to load AWS config: %w", err)
	}

	smClient := secretsmanager.NewFromConfig(cfg)
	result, err := smClient.GetSecretValue(ctx, &secretsmanager.GetSecretValueInput{
		SecretId: &secretName,
	})
	if err != nil {
		return "", "", fmt.Errorf("failed to get secret: %w", err)
	}

	var secret struct {
		DBURL   string `json:"db_url"`
		DBToken string `json:"db_token"`
	}
	if err := json.Unmarshal([]byte(*result.SecretString), &secret); err != nil {
		return "", "", fmt.Errorf("failed to parse secret: %w", err)
	}

	slog.Info("Connecting to remote Turso database")
	return secret.DBURL, secret.DBToken, nil
}
