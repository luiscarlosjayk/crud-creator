package routes

import (
	"log/slog"
	"net/http"
	"strconv"

	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/domain/services"
	"github.com/crud-creator/go/internal/appctx"
	"github.com/go-chi/chi/v5"
)

// ItemDeleteHandler deletes an item
func ItemDeleteHandler(w http.ResponseWriter, r *http.Request) {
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

	err = itemService.Delete(r.Context(), id)
	if err != nil {
		if db.IsNotFound(err) {
			http.Error(w, "Item not found", http.StatusNotFound)
			return
		}
		slog.Error("failed to delete item", "error", err)
		http.Error(w, "Failed to delete item", http.StatusInternalServerError)
		return
	}

	http.Redirect(w, r, "/items", http.StatusSeeOther)
}
