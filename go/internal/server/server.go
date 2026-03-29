package server

import (
	"net/http"

	"github.com/crud-creator/go/internal/appctx"
	"github.com/crud-creator/go/internal/auth"
	"github.com/crud-creator/go/internal/routes"
	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
)

// NewRouter creates and configures the Chi router
func NewRouter(appState *appctx.AppState) http.Handler {
	r := chi.NewRouter()

	// Global middleware
	r.Use(middleware.Logger)
	r.Use(middleware.Recoverer)
	r.Use(func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			ctx := appctx.ContextWithAppState(r.Context(), appState)
			next.ServeHTTP(w, r.WithContext(ctx))
		})
	})

	// Auth middleware
	r.Use(auth.Middleware(appState.CognitoSettings, appState.Repository))

	// Static files
	fs := http.FileServer(http.Dir("./assets"))
	r.Handle("/assets/*", http.StripPrefix("/assets", fs))

	// Health check
	r.Get("/health", routes.HealthHandler)

	// Landing page
	r.Get("/", routes.LandingHandler)

	// Auth routes
	r.Get("/auth/login", routes.LoginHandler)
	r.Get("/auth/callback", routes.CallbackHandler)
	r.Get("/auth/logout", routes.LogoutHandler)

	// Item CRUD routes - more specific paths before parameterized paths
	r.Get("/items/new", routes.ItemCreateHandler)
	r.Post("/items", routes.ItemStoreHandler)
	r.Get("/items/{id}/edit", routes.ItemEditHandler)
	r.Post("/items/{id}/edit", routes.ItemUpdateHandler)
	r.Post("/items/{id}/delete", routes.ItemDeleteHandler)

	// Item list and get - parameterized paths
	r.Get("/items/{id}", routes.ItemGetHandler)
	r.Get("/items", routes.ItemListHandler)

	return r
}
