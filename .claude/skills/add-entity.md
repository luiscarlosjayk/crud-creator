---
description: "Scaffold a new CRUD entity (struct, service, routes, templates) following the Item pattern"
user-invocable: true
argument-description: "<EntityName> [flavor] — EntityName in PascalCase (e.g., Project). Optional flavor: rust, go, typescript. If omitted, scaffolds for all flavors."
---

# Add Entity

Scaffold a complete CRUD entity across one or all flavors of the crud-creator monorepo, following the existing Item entity as a reference.

## Arguments

Parse `$ARGUMENTS` to extract:
- **EntityName** (required): PascalCase name, e.g., `Project`, `Invoice`, `Task`
- **flavor** (optional): `rust`, `go`, or `typescript`. If omitted, scaffold for all three.

If EntityName is missing, ask the user.

## Naming Conventions

Derive all naming variants upfront from EntityName (example: `Project`):

| Variant | Example |
|---------|---------|
| PascalCase | `Project` |
| snake_case | `project` |
| kebab-case | `project` |
| SCREAMING_SNAKE | `PROJECT` |
| Plural PascalCase | `Projects` |
| Plural snake_case | `projects` |
| Plural kebab-case | `projects` |
| KIND constant | `"project"` |
| Edge name | `has_project` |
| Edge struct | `HasProject` |

## CRITICAL: Read Before Writing

Before generating ANY code, you MUST read the corresponding Item entity files for the target flavor(s). This ensures generated code matches current conventions exactly.

## Rust Flavor

### Reference files to READ first:
- `rust/packages/domain/src/entities/item.rs` — struct, Node trait, Edge trait
- `rust/packages/domain/src/entities/mod.rs` — module exports
- `rust/packages/domain/src/services/item_service.rs` — CRUD service
- `rust/packages/domain/src/services/mod.rs` — module exports
- `rust/packages/website/src/routes/item/mod.rs` — route registration
- `rust/packages/website/src/routes/item/list.rs` — list handler
- `rust/packages/website/src/routes/item/get.rs` — get handler
- `rust/packages/website/src/routes/item/create.rs` — create handler
- `rust/packages/website/src/routes/item/update.rs` — update handler
- `rust/packages/website/src/routes/item/delete.rs` — delete handler
- `rust/packages/website/src/routes/mod.rs` — routes module exports
- `rust/packages/website/src/html/pages/item/list.rs` — list page template
- `rust/packages/website/src/html/pages/item/detail.rs` — detail page template
- `rust/packages/website/src/html/pages/item/form.rs` — form page template
- `rust/packages/website/src/html/pages/item/mod.rs` — pages module
- `rust/packages/website/src/html/pages/mod.rs` — pages root module
- `rust/packages/website/src/html/components/item/card.rs` — card component
- `rust/packages/website/src/html/components/item/form_fields.rs` — form fields component
- `rust/packages/website/src/html/components/item/mod.rs` — components module
- `rust/packages/website/src/html/components/mod.rs` — components root module
- `rust/packages/website/src/html/components/nav_menu.rs` — nav menu (to add link)
- `rust/packages/website/src/main.rs` — route merging

### Files to CREATE:
1. `rust/packages/domain/src/entities/{entity}.rs` — Entity struct + CreateEntity + Status enum + Node trait + Edge struct
2. `rust/packages/domain/src/services/{entity}_service.rs` — CRUD service (list_by_org, get_by_id, create, update, delete)
3. `rust/packages/website/src/routes/{entity}/mod.rs` — Router with `{entity}_routes() -> Router<AppState>`
4. `rust/packages/website/src/routes/{entity}/list.rs` — List handler
5. `rust/packages/website/src/routes/{entity}/get.rs` — Get handler
6. `rust/packages/website/src/routes/{entity}/create.rs` — Create handler
7. `rust/packages/website/src/routes/{entity}/update.rs` — Update handler
8. `rust/packages/website/src/routes/{entity}/delete.rs` — Delete handler
9. `rust/packages/website/src/html/pages/{entity}/mod.rs` — Pages module
10. `rust/packages/website/src/html/pages/{entity}/list.rs` — List page
11. `rust/packages/website/src/html/pages/{entity}/detail.rs` — Detail page
12. `rust/packages/website/src/html/pages/{entity}/form.rs` — Form page
13. `rust/packages/website/src/html/components/{entity}/mod.rs` — Components module
14. `rust/packages/website/src/html/components/{entity}/card.rs` — Card component
15. `rust/packages/website/src/html/components/{entity}/form_fields.rs` — Form fields

### Files to MODIFY:
1. `rust/packages/domain/src/entities/mod.rs` — Add `pub mod {entity};` and re-exports
2. `rust/packages/domain/src/services/mod.rs` — Add `pub mod {entity}_service;` and re-exports
3. `rust/packages/website/src/routes/mod.rs` — Add `pub mod {entity};` and re-export `{entity}_routes`
4. `rust/packages/website/src/main.rs` — Add `.merge({entity}_routes())` before `.with_state()`
5. `rust/packages/website/src/html/pages/mod.rs` — Add `pub mod {entity};`
6. `rust/packages/website/src/html/components/mod.rs` — Add `pub mod {entity};`
7. `rust/packages/website/src/html/components/nav_menu.rs` — Add nav link to `/{entities}`

---

## Go Flavor

### Reference files to READ first:
- `go/internal/domain/entities/item.go` — struct, Node interface
- `go/internal/domain/services/item_service.go` — CRUD service
- `go/internal/routes/item_list.go` — list handler
- `go/internal/routes/item_get.go` — get handler
- `go/internal/routes/item_create.go` — create handler (GET /new + POST /store)
- `go/internal/routes/item_update.go` — edit + update handlers
- `go/internal/routes/item_delete.go` — delete handler
- `go/internal/server/server.go` — route registration
- `go/templates/pages/item_list.templ` — list page
- `go/templates/pages/item_detail.templ` — detail page
- `go/templates/pages/item_form.templ` — form page
- `go/templates/components/item_card.templ` — card component
- `go/templates/components/item_form_fields.templ` — form fields
- `go/templates/components/nav_menu.templ` — nav menu (to add link)

### Files to CREATE:
1. `go/internal/domain/entities/{entity}.go` — Entity struct + Node interface + CreateEntity
2. `go/internal/domain/services/{entity}_service.go` — CRUD service
3. `go/internal/routes/{entity}_list.go` — List handler
4. `go/internal/routes/{entity}_get.go` — Get handler
5. `go/internal/routes/{entity}_create.go` — Create + Store handlers
6. `go/internal/routes/{entity}_update.go` — Edit + Update handlers
7. `go/internal/routes/{entity}_delete.go` — Delete handler
8. `go/templates/pages/{entity}_list.templ` — List page
9. `go/templates/pages/{entity}_detail.templ` — Detail page
10. `go/templates/pages/{entity}_form.templ` — Form page
11. `go/templates/components/{entity}_card.templ` — Card component
12. `go/templates/components/{entity}_form_fields.templ` — Form fields

### Files to MODIFY:
1. `go/internal/server/server.go` — Add route registrations (follow the Item pattern: specific routes before parameterized)
2. `go/templates/components/nav_menu.templ` — Add nav link to `/{entities}`

### Post-generation:
Run `cd go && templ generate` to generate the `*_templ.go` files.

---

## TypeScript Flavor

### Reference files to READ first:
- `typescript/src/domain/entities/item.ts` — interface + KIND constant
- `typescript/src/domain/services/item-service.ts` — CRUD service class
- `typescript/src/routes/item/index.tsx` — all routes in one file
- `typescript/src/views/pages/item/List.tsx` — list page
- `typescript/src/views/pages/item/Detail.tsx` — detail page
- `typescript/src/views/pages/item/Form.tsx` — form page
- `typescript/src/views/components/item/Card.tsx` — card component
- `typescript/src/views/components/item/FormFields.tsx` — form fields
- `typescript/src/views/components/NavMenu.tsx` — nav menu (to add link)
- `typescript/src/index.tsx` — route registration

### Files to CREATE:
1. `typescript/src/domain/entities/{entity}.ts` — Interface + KIND constant + CreateEntity type
2. `typescript/src/domain/services/{entity}-service.ts` — CRUD service class
3. `typescript/src/routes/{entity}/index.tsx` — All route handlers (list, get, create, update, delete, new, edit)
4. `typescript/src/views/pages/{entity}/List.tsx` — List page component
5. `typescript/src/views/pages/{entity}/Detail.tsx` — Detail page component
6. `typescript/src/views/pages/{entity}/Form.tsx` — Form page component
7. `typescript/src/views/components/{entity}/Card.tsx` — Card component
8. `typescript/src/views/components/{entity}/FormFields.tsx` — Form fields component

### Files to MODIFY:
1. `typescript/src/index.tsx` — Add `import { create{Entity}Routes } from './routes/{entity}'` and `app.route('/{entities}', create{Entity}Routes(repo))`
2. `typescript/src/views/components/NavMenu.tsx` — Add nav link to `/{entities}`

---

## After Scaffolding

1. Report what was created and modified for each flavor
2. Suggest running `/fix-flavor <flavor>` to verify it compiles
3. Suggest running `/run-flavor <flavor>` to test in the browser
