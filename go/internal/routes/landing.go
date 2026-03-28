package routes

import (
	"net/http"

	"github.com/crud-creator/go/internal/auth"
	"github.com/crud-creator/go/templates/pages"
)

// LandingHandler serves the landing page
func LandingHandler(w http.ResponseWriter, r *http.Request) {
	// Check if user is authenticated
	claims := auth.UserClaimsFromContext(r.Context())

	if claims != nil {
		// Redirect authenticated users to items list
		http.Redirect(w, r, "/items", http.StatusFound)
		return
	}

	// Render landing page
	w.Header().Set("Content-Type", "text/html")
	pages.Landing().Render(r.Context(), w)
}
