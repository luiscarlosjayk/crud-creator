package main

import (
	"context"
	"flag"
	"log/slog"
	"net/http"
	"os"
	"strings"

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

	// Connect to database
	dbURL := os.Getenv("DATABASE_URL")
	if dbURL == "" {
		if strings.HasPrefix(env, "prod") {
			dbURL = os.Getenv("TURSO_DATABASE_URL")
			if dbURL == "" {
				slog.Error("TURSO_DATABASE_URL not set in production")
				os.Exit(1)
			}
		} else {
			dbURL = "file:./app.db"
		}
	}

	conn, err := db.OpenConnection(ctx, dbURL, os.Getenv("TURSO_API_TOKEN"))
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
		os.Getenv("COGNITO_DOMAIN"),
		os.Getenv("COGNITO_CLIENT_ID"),
		os.Getenv("COGNITO_CLIENT_SECRET"),
		os.Getenv("COGNITO_REDIRECT_URI"),
	)
	if err != nil {
		slog.Error("failed to setup cognito", "error", err)
		os.Exit(1)
	}

	// Pre-warm JWKS cache
	if err := cognitoSettings.WarmJwksCache(ctx); err != nil {
		slog.Warn("failed to warm jwks cache", "error", err)
	}

	// Create app state
	appState := &appctx.AppState{
		Repository:       repo,
		CognitoSettings:  cognitoSettings,
		Environment:      appctx.ParseEnvironment(env),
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
