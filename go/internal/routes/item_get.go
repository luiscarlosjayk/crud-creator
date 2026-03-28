package routes

import (
	"log/slog"
	"net/http"
	"strconv"

	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/domain/services"
	"github.com/crud-creator/go/internal/appctx"
	"github.com/crud-creator/go/templates/pages"
	"github.com/go-chi/chi/v5"
)

// ItemGetHandler retrieves a single item by ID
func ItemGetHandler(w http.ResponseWriter, r *http.Request) {
	appState := appctx.AppStateFromContext(r.Context())
	if appState == nil {
		http.Error(w, "Internal error", http.StatusInternalServerError)
		return
	}

	idStr := chi.URLParam(r, "id")
	id, err := strconv.ParseUint(idStr, 10, 64)
	if err != nil {
		http.Error(w, "Invalid item ID", http.StatusBadRequest)
		return
	}

	itemService := services.NewItemService(appState.Repository)

	item, err := itemService.GetByID(r.Context(), id)
	if err != nil {
		if db.IsNotFound(err) {
			http.Error(w, "Item not found", http.StatusNotFound)
			return
		}
		slog.Error("failed to get item", "error", err)
		http.Error(w, "Failed to get item", http.StatusInternalServerError)
		return
	}

	w.Header().Set("Content-Type", "text/html")
	pages.ItemDetail(item).Render(r.Context(), w)
}
