package appctx

import (
	"context"
	"strings"

	"github.com/crud-creator/go/internal/auth"
	"github.com/crud-creator/go/internal/db"
)

// Environment represents the deployment environment
type Environment string

const (
	Local Environment = "local"
	Dev   Environment = "dev"
	Prod  Environment = "prod"
)

// ParseEnvironment parses an environment string
func ParseEnvironment(env string) Environment {
	env = strings.ToLower(strings.TrimSpace(env))
	switch env {
	case "dev":
		return Dev
	case "prod":
		return Prod
	default:
		return Local
	}
}

// IsLocal returns true if environment is local
func (e Environment) IsLocal() bool {
	return e == Local
}

// IsProduction returns true if environment is production
func (e Environment) IsProduction() bool {
	return e == Prod
}

// String returns string representation
func (e Environment) String() string {
	return string(e)
}

// AppState holds application state that's shared across handlers
type AppState struct {
	Repository      db.SimpleGraph
	CognitoSettings *auth.CognitoSettings
	Environment     Environment
}

// contextKey is used for storing AppState in context
type contextKey string

const appStateKey contextKey = "app_state"

// ContextWithAppState adds AppState to context
func ContextWithAppState(ctx context.Context, state *AppState) context.Context {
	return context.WithValue(ctx, appStateKey, state)
}

// AppStateFromContext retrieves AppState from context
func AppStateFromContext(ctx context.Context) *AppState {
	state, ok := ctx.Value(appStateKey).(*AppState)
	if !ok {
		return nil
	}
	return state
}
