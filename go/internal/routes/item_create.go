package routes

import (
	"fmt"
	"log/slog"
	"net/http"

	"github.com/crud-creator/go/internal/auth"
	"github.com/crud-creator/go/internal/domain/services"
	"github.com/crud-creator/go/internal/appctx"
	"github.com/crud-creator/go/templates/pages"
)

// ItemCreateHandler renders the create item form
func ItemCreateHandler(w http.ResponseWriter, r *http.Request) {
	appState := appctx.AppStateFromContext(r.Context())
	if appState == nil {
		http.Error(w, "Internal error", http.StatusInternalServerError)
		return
	}

	w.Header().Set("Content-Type", "text/html")
	pages.ItemForm(nil).Render(r.Context(), w)
}

// ItemStoreHandler creates a new item
func ItemStoreHandler(w http.ResponseWriter, r *http.Request) {
	appState := appctx.AppStateFromContext(r.Context())
	orgCtx := auth.OrgContextFromContext(r.Context())

	if appState == nil || orgCtx == nil {
		http.Error(w, "Internal error", http.StatusInternalServerError)
		return
	}

	if err := r.ParseForm(); err != nil {
		http.Error(w, "Invalid form data", http.StatusBadRequest)
		return
	}

	name := r.FormValue("name")
	description := r.FormValue("description")

	if name == "" {
		http.Error(w, "Name is required", http.StatusBadRequest)
		return
	}

	itemService := services.NewItemService(appState.Repository)
	item, err := itemService.Create(r.Context(), name, description, orgCtx.OrganizationID)
	if err != nil {
		slog.Error("failed to create item", "error", err)
		http.Error(w, "Failed to create item", http.StatusInternalServerError)
		return
	}

	http.Redirect(w, r, fmt.Sprintf("/items/%d", item.ID), http.StatusSeeOther)
}
