package routes

import (
	"fmt"
	"log/slog"
	"net/http"
	"strconv"

	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/domain/services"
	"github.com/crud-creator/go/internal/appctx"
	"github.com/crud-creator/go/templates/pages"
	"github.com/go-chi/chi/v5"
)

// ItemEditHandler renders the edit item form
func ItemEditHandler(w http.ResponseWriter, r *http.Request) {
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
	pages.ItemForm(item).Render(r.Context(), w)
}

// ItemUpdateHandler updates an existing item
func ItemUpdateHandler(w http.ResponseWriter, r *http.Request) {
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

	if err := r.ParseForm(); err != nil {
		http.Error(w, "Invalid form data", http.StatusBadRequest)
		return
	}

	name := r.FormValue("name")
	description := r.FormValue("description")
	status := r.FormValue("status")

	if name == "" {
		http.Error(w, "Name is required", http.StatusBadRequest)
		return
	}

	if status == "" {
		status = "active"
	}

	itemService := services.NewItemService(appState.Repository)
	item, err := itemService.Update(r.Context(), id, name, description, status)
	if err != nil {
		if db.IsNotFound(err) {
			http.Error(w, "Item not found", http.StatusNotFound)
			return
		}
		slog.Error("failed to update item", "error", err)
		http.Error(w, "Failed to update item", http.StatusInternalServerError)
		return
	}

	http.Redirect(w, r, fmt.Sprintf("/items/%d", item.ID), http.StatusSeeOther)
}
