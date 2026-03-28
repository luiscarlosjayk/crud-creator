package routes

import (
	"log/slog"
	"net/http"

	"github.com/crud-creator/go/internal/auth"
	"github.com/crud-creator/go/internal/domain/services"
	"github.com/crud-creator/go/internal/appctx"
	"github.com/crud-creator/go/templates/pages"
)

// ItemListHandler lists all items for the organization
func ItemListHandler(w http.ResponseWriter, r *http.Request) {
	appState := appctx.AppStateFromContext(r.Context())
	orgCtx := auth.OrgContextFromContext(r.Context())

	if appState == nil || orgCtx == nil {
		http.Error(w, "Internal error", http.StatusInternalServerError)
		return
	}

	itemService := services.NewItemService(appState.Repository)

	items, err := itemService.ListByOrg(r.Context(), orgCtx.OrganizationID)
	if err != nil {
		slog.Error("failed to list items", "error", err)
		http.Error(w, "Failed to list items", http.StatusInternalServerError)
		return
	}

	w.Header().Set("Content-Type", "text/html")
	pages.ItemList(items).Render(r.Context(), w)
}
