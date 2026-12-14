# Overlays

Fixes to the upstream spec, written as [OpenAPI Overlay 1.0](https://spec.openapis.org/overlay/v1.0.0.html)
documents in `spec/<api>/overlays`. `spec/<api>/openapi.yaml` stays an exact copy of upstream (the
weekly sync overwrites it). The overlays are applied on top of it on every codegen.

- `cargo xtask apply-overlays` (run by `just codegen`) applies, for every API, each `*.yaml` / `*.yml`
  file of its `overlays` folder in file-name order, writing `target/codegen/<api>/openapi.yaml`, the
  generator's `inputSpec`.
- Some schemas (`PlaceRef`, `UpdatePreferencesRequest`, ...) are in more than one spec: a fix to one
  of them needs an overlay in each.
- `/auth/switch-career` is declared upstream in the students spec. Overlays move it to the auth one,
  next to the login: when upstream changes it, update `auth/overlays/05-switch-career.yaml`.
- Use a numeric prefix to control order, e.g. `01-nullable-dates.yaml`.
- `update` on an object merges recursively (primitives and nested arrays are replaced);
  `update` on an array appends one entry; `remove: true` deletes the selected node.
- A `target` that matches no nodes (or matches a primitive) fails the codegen. This usually means
  upstream changed or fixed that part of the spec. Update or delete the action.

```yaml
overlay: 1.0.0
info:
  title: Booking fixes
  version: 1.0.0
actions:
  - target: $.components.schemas.Booking.properties.endsAt
    description: upstream returns null for open-ended bookings
    update:
      nullable: true
```

Every variant of a `oneOf` union with a `discriminator` should declare the discriminator property,
as an enum, in its own `properties`. openapi-generator (7.28.0 or later) then implements
`Serialize`/`Deserialize` for the union, passing the whole object, tag included, to the variant.
When upstream omits it, the generator falls back to `#[serde(tag = "...")]`. Real payloads still
deserialize, but the mock never sends an undeclared property. Declare it with an overlay, as
`students/overlays/03-booking-place-ref-type.yaml` does.

For generator-only issues (type or name mappings, normalizer rules) prefer options in
`spec/<api>/codegen/rust.yml`. For the shape of the generated code use `spec/templates`, shared by every API.
