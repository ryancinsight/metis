# What Métis should take from Rune

**Prioritize readable text and safe editing.** [Follow-up status](https://github.com/ryancinsight/metis/issues/697) tracks changes after this baseline. A native form can pass a semantic assertion while showing two different identifiers as the same pair of boxes. Use Rune's cluster-based font selection and timed inspection techniques. Keep Métis's native driver, DOM, WebView, IPC and provider boundaries.

This [ADR 0003](../0003-framework-conformance.md) comparison records recommendations only. At the start of the audit on 2026-12-17 the default heads were [Métis main, `875e913a`](https://github.com/ryancinsight/metis/commit/875e913a496e4d3cfdd5085ef94867fcf270676e) and [Rune dev, `d72137dd`](https://github.com/anomalyco/rune/commit/d72137dd89095dedbe59e677477ad34992bc52a0). Rune describes a [pre-release Git dependency][readme]. No dependency, API decision, support claim or release changes here.

Rune's [example app][hello] builds a keyed element tree from Rust state. Its runtime owns layout, drawing and interaction. [Métis](../../../README.md) also has to preserve existing HTML/CSS frontends and capability-checked IPC across native and browser hosts. A focused control should keep its identity and text through layout, expose the same state to accessibility and paint what the user entered.

## Reproduced gaps

Four extra tests against unchanged Métis production sources give the same result in debug and release. Three fail and the long jump passes. These are synthetic desktop cases. The [open risks](../../../gap_audit.md#rune-comparison-patch) and [release checklist](../../backlog/v1-release-checklist.md) retain the work.

### 1. Two identifiers share one native image

With a fresh [native form driver](../../../crates/metis-app/src/frontend/native/driver_tests.rs) per value, dispatch accessibility `SetValue` to `label-patient`. Check the model, semantic value, native tree and the entire presented RGBA plane against the form framebuffer. Both Japanese values round-trip and the native trees differ. The visible field shows two missing glyphs in both runs.

| Pair | Métis form, 800 × 600 | Rune label, 320 × 200 |
| --- | ---: | ---: |
| 東京 → 大阪 | **0 changed pixels** | 280 changed pixels |
| AB → CD | 158 changed pixels | 166 changed pixels |

Count a pixel once if any channel differs at that position **within the same renderer**. The surfaces use different typography and layouts. The Latin pair controls for a frozen display. Pixel inequality alone cannot establish correct glyphs.

- **Cause.** The [two embedded faces](../../../crates/metis-platform/src/typeface/faces.rs) map all four Han characters to [`GlyphId::NOTDEF`][glyph]. [Measurement and drawing][advance] iterate over scalars. The [field hit test][hit] walks graphemes but measures each separately. Adding glyphs alone leaves contextual shaping, caret placement and bidi unresolved.
- **Incorporate.** Resolve a face for each grapheme cluster, shape contiguous compatible runs, and keep a map from source byte ranges to positioned glyphs and visual caret stops. Rune separates [face selection][select], [cluster mapping][cluster] and [bidi ordering][bidi]. Share this result across measurement, drawing, selection, hit testing and IME positioning. Keep DOM text in the browser.
- **Acceptance.** Pin a licensed test font and independently check face identity, glyph IDs and cluster ranges for the two labels, combining marks, emoji and mixed Arabic/Latin text. Check direction-aware caret and pointer round trips at multiple scales. Surface unsupported coverage explicitly. Bound decoded font data and cache bytes. Invalidate on changes to text, faces, size, scale, direction or locale.

### 2. Backspace has two native meanings

From focused `drive`, append one suffix with `NativeDriver::type_text`, then deliver plain Backspace. In the final case start and update composition without committing. The [panel editor](../../../crates/metis-platform/src/native/controls/editor.rs) returns to `drive` in all seven cases. The [application form][patient] differs in five.

| Input | Form after one Backspace | Finding |
| --- | --- | --- |
| `x` or `界` | `drive` | Both single-scalar controls pass |
| `e` + U+0301 | `drivee` | Accent removed separately |
| 👩‍🔬 | `drive` + U+1F469 + U+200D | Trailing joiner |
| 🇯🇵 or 👋🏽 | `drive` + U+1F1EF or `drive👋` | Half a flag or a stripped modifier |
| Active preedit 東京 | `driv`, preview cleared | A key changes the committed value before composition finishes |

The [form dispatch][dispatch] calls scalar suffix deletion during composition and [replacing inputs][set-inputs] clears the preview. The panel reserves editing keys for the composition. Rune [separates caret and deletion policy][delete] and tests [whole emoji deletion][emoji]. Rune deliberately removes some accents separately. Whole-grapheme deletion is the **recommended Métis policy** based on the existing panel. The accent case is a policy divergence.

**First change.** Share native edit boundaries and composition ownership. Keep the demo's 128-byte validation and the panel's own limit. Verify rejected replacements preserve state, selection and frame. During preedit, check Backspace, Enter, Escape, focus loss, cancel and one commit. Check that no premature submit occurs. Test the [browser's UTF-16 boundary][browser-text] separately. Synthetic events establish handler behavior only.

### 3. A bounded list can still overflow

[VirtualList][list] already has constant-time uniform lookup and a Fenwick tree for variable extents. For three 17-pixel rows, `window(17, 1)` intersects row 1. Any positive overscan should return `0..3`. With `usize::MAX - 1`, the exclusive end adds `2 + margin` before clipping and panics in both profiles. The largest passing adjacent margin is `usize::MAX - 2`.

**Fix before host integration.** For a nonempty visible range `[a,b)` in `n` rows, widen to `[a.saturating_sub(k), b + min(k, n - b))`. Since `b ≤ n`, the addition stays at most `n`. Exercise both storage modes, integer limits, zero viewport, zero-height rows and end clamps. Preserve the current empty-window rule.

## What the hosts still need

**Keyed row projection.** [Subsequent Métis results and capture](../../manual/keyed-list.md) cover both hosts. The [result explorer][explorer] caps data at 256 rows and [reuses eight DOM slots][slots]. The general extent index has no production host consuming its window at this revision. Rune's [lazy builders][rows] separate stable keys, measurements and row construction. Keep the Métis index and implement that separation at the projection boundary.

- On each side use 20,000 rows repeating heights 24, 48, 96, 36 and 72 with 4 units between rows. Each complete group spans 296. Total extent is `4,000 × 296 − 4 = 1,183,996`. Row 18,000 starts at `3,600 × 296 = 1,065,600`. A 500-unit viewport intersects nine rows, `18000..18009`. The first eight use 476 units including gaps and the ninth reaches 516.
- **Executed.** Métis returns the exact offset and interval with each gap charged to its preceding row. Rune's public runtime reports that interval with row 18,000 at y = 0. Its first frame called the key function 20,000 times and built 10 rows. The jump called it zero times and built 15 rows. Counts describe this fixture only. [Rune can force a full mount][forced] after repeated retries.
- **Adopt with limits.** Use stable keys for the top visible row and its intra-row offset, selection, focus and callbacks. Recalculate on prepend, reorder, measured height changes and resize. Define removal behavior and reject duplicate keys. Measure key scans, mounted rows and allocations separately. Require a bounded recovery path and compare wheel and keyboard scroll with explicit prefix sums on native and DOM hosts. Keep the planned 10,000-row capture.

**Timed semantic and pixel replay.** [Subsequent software checks](../../../crates/metis-frontend/tests/timed_frame.rs) exercise the local clock boundary. [Rune tooling][timeline] associates scripted events and snapshots with the same timeline. A [hello][hello] tap at 100 ms gave the following observations at scale 1. Repeating 200 ms produced identical decoded pixels and parsed tree.

| Sample | Switch state | Knob x | Animating |
| --- | --- | ---: | --- |
| 0 ms | Unchecked | 143.00 | No |
| 200 ms | Focused, checked | 146.28 | Yes |
| 1,000 ms | Focused, checked | 159.00 | No |

The switch is logically on before its knob arrives. The target moves exactly 16 points. This is a useful test of state versus presentation. Métis already has [bounded semantic steps][plan], a [retained offscreen plane][driver], [explicit presentation time][clock] and [transition samples][capture]. Its native form takes elapsed wall time on each batch. Use a test-owned monotone clock at that boundary and record step, focus, semantic value, bounds, damage and pixels together. Require exact endpoints, documented intermediate samples, interrupted motion, reduced motion and no pending idle tick. Keep timers for real IPC deadlines independent. Use synthetic data and preserve separate live-window and WebDriver evidence.

## Adoption decisions

These priorities refer to [backlog IDs](../../../backlog.md) with the `METIS-` prefix omitted. The 0.6 installed-host gates stay open. A change to a public contract or provider boundary still needs the applicable decision and approval. The remaining comparisons are source reviews except where an execution result is recorded.

| Priority and owner | What Rune demonstrates | What to do in Métis and how to verify it |
| --- | --- | --- |
| First · TEXT-001, INPUT-001 | Cluster mapping and explicit [composition][ime] | Protect committed edits first. Then qualify visible glyphs and shaped geometry in 0.7.2 and 0.7.3. Run the same strings through the panel, supervised form and browser. Include a real installed IME. |
| First · LIST-002 | Keyed viewport builders | Fix the end bound independently. Before 0.7.6 settle the [overflow style decision](../0013-strict-style-contract.md). Preserve the measured index and test stable identity through mutations. |
| High · COMPONENT-001 | Keyed [mount and unmount][mount], [generation checks][generation] and [explicit effects][machine] | [ADR 0065](../0065-keyed-component-ownership.md) adopts typed messages, borrowed views and one replaceable effect per mount for [#703](https://github.com/ryancinsight/metis/issues/703). Reuse [subscriptions][sub], [resource completions][resource] and [browser epochs][epoch]. For each live key own its listeners, pending work and focus. After disposal, cancel work and reject late results even when the key remounts. Reorder must preserve state. Require exactly one cleanup per mount on both hosts. |
| High · [#712](https://github.com/ryancinsight/metis/issues/712) · A11Y-001, INPUT-001 | [Unstyled tabs][tabs], [roving focus][roving] and [frame audit][audit] | The [native adapter][panel-ax] represents tabs as buttons with selection state in a navigation group. Decide exact role mappings with Moirai. Share keyboard rules where the host needs them. Test disabled items, RTL, manual activation and focus return. Add a check that navigable controls have a name and valid focus target. The [browser dialog][dialog] uses automatic tab activation. [Installed Orca results](../../manual/browser/installed-readers.md) cover both dismissal paths. Native tab speech remains open. |
| High · ANIMATION-001, CONFORMANCE-001 | Timed script, tree and capture in one run | Add deterministic time and the joint observation above to a local test fixture first. The [existing transition contract](../0060-bounded-property-transitions.md) covers interruptions and reduced motion. Defer [springs][spring] until a spatial interaction needs velocity continuity. |
| [#714](https://github.com/ryancinsight/metis/issues/714) · I18N-001, WORKBENCH-DESIGN-001 | [Design tokens][tokens], [component examples][gallery], [checked translation keys][i18n] | The [shared gallery](../../VERIFICATION.md#localized-control-gallery) uses the [catalog][catalog], semantic colors and spacing across software and DOM. It verifies long Hebrew labels, narrow wrapping, validation, focus, disabled state, high contrast, accessible names and stable commands. |
| [#713](https://github.com/ryancinsight/metis/issues/713) · WORKBENCH-DESIGN-001 | [Design tokens][tokens] | [Shared roles](../../../scripts/design/README.md) map to [native controls][paint], [form themes][themes], the gallery and workbench CSS. [Pixel and geometry checks](../../VERIFICATION.md#semantic-control-tokens) measure gaps, normal and disabled text, and keyboard focus in light, dark and high contrast. |
| [#716](https://github.com/ryancinsight/metis/issues/716) · GRAPHICS-001, PERF-001 | [Frame rebuild causes][why], [measurement separated from application][measure], [bounded pixel attribution][blame] | Keep [layout and semantic reuse][cache], [DOM write suppression][dom] and damage-limited paint. The [synthetic tests](../../VERIFICATION.md#synthetic-frame-diagnostics) measure frame costs by cause and replay the first mismatched pixel with bounded attribution. [#715](https://github.com/ryancinsight/metis/issues/715) checks [fresh layout and redraw](../../VERIFICATION.md#incremental-repaint-comparison) after reflow, overlap, opacity, clipping, movement, removal and stacking changes. |
| Optional · MIGRATION-001 | [Toolchain diagnosis][doctor] and a [generated interaction test][new] | Extend the existing [scaffold and watch loop][cli] with a small state-changing smoke test and actionable prerequisite checks. Keep build failures visible. Dynamic code patching adds little to current qualification. |
| Defer · DESKTOP-001, MOBILE-001 | [Native windows][window], [iOS][ios] and [Android][android] host adapters | Use as lifecycle checklists. Require independent launch, suspend, IME, accessibility, capability-denial and shutdown evidence per supported target. Keep embedding, rich media and specialized editors consumer-driven. |

**Architecture boundary.** [ADR 0002](../0002-web-application-contract.md) retains HTML/CSS for Tauri migration. Rune's [web accessibility mirror][mirror] serves its canvas. Adding another mirror to semantic DOM controls would risk duplicate focus and announcements. Keep [Moirai and Iris ownership](../../ARCHITECTURE.md), [host authority](../0011-host-authority-policy.md) and explicit [raster/WebGPU selection][canvas]. A second window loop, GPU stack, executor or layout engine would duplicate those responsibilities. Revisit acceleration only with matched workload, resource and recovery evidence.

## Verification record

- Apple silicon, macOS 27.0.1, pinned Rust 1.97.0 and 1.99.1 respectively. Métis source manifest 0.5.0 and checklist target 0.6.0 are distinct. All runs used the committed dependency locks. Each test has a 60-second nextest limit.
- **Métis.** `cargo nextest run --locked -p metis-app -p metis-frontend -p metis-ui-lang -p metis-platform -p metis-web --lib --tests` passed 657 tests. The four audit cases ran separately in a disposable checkout. A seven-step `--metis-native-drive` run set and checked each Japanese value before submitting the synthetic example and verifying two audit records.
- **Rune.** 261 selected library tests passed across three runs. Core/edit/motion/headless contributed 110, text 123 and reference rendering 28. Filters excluded 1,233 and 982 tests in the first two groups. Some font tests can return early, so the separate label captures establish the observed distinction. The public consumer also found one unnamed button and zero unnamed findings after labeling it.
- **Rune follow-up.** At [`6c45abd0`](https://github.com/anomalyco/rune/blob/6c45abd088ebae4649d0527bfba10c85974133b2/crates/rune-runtime/src/runtime/selection/touch_ui.rs#L67-L93) the eight captures, parsed trees, accessibility findings and list counts matched the original run. In 12 field cases across two widths, selection kind and revision matched the full snapshot. The handle query matched after excluding the toolbar rectangle. Once shaping is correct, let Métis callers request just the selection state, handle positions or full geometry they need. Check against full layout before measuring savings.
- **Limits.** The combined Rune top-level test build failed before execution at [the macOS test hook][hook] with E0277 on a by-value `self`. The unmodified `hello` binary built with warnings under `--profile test`. It and a separate public API consumer ran without that hook. The audited runs used unchanged production sources. No browser engine, installed IME, screen reader, mobile device, packaged app or matched performance comparison ran here.

[glyph]: ../../../crates/metis-platform/src/typeface.rs#L274-L282
[advance]: ../../../crates/metis-platform/src/typeface/text.rs#L173-L266
[hit]: ../../../crates/metis-platform/src/native/controls/paint/field.rs#L32-L61
[patient]: ../../../crates/metis-app/src/frontend/native/patient_field.rs#L32-L40
[dispatch]: ../../../crates/metis-app/src/frontend/native.rs#L128-L252
[set-inputs]: ../../../crates/metis-frontend/src/app.rs#L252-L268
[browser-text]: ../../../crates/metis-web/src/browser/text_policy.rs#L406-L435
[list]: ../../../crates/metis-ui-lang/src/layout/virtual_list.rs#L164-L195
[explorer]: ../../../crates/metis-frontend/src/result_explorer/types.rs
[slots]: ../../../crates/metis-web/src/view_explorer.rs
[plan]: ../../../crates/metis-app/src/invocation/drive.rs
[driver]: ../../../crates/metis-platform/src/native/driver/offscreen.rs
[clock]: ../../../crates/metis-frontend/src/presentation.rs#L125-L169
[capture]: ../../../examples/presentation/capture.rs#L214-L279
[sub]: ../../../crates/metis-frontend/src/reactive/subscription.rs
[resource]: ../../../crates/metis-frontend/src/reactive/resource.rs
[epoch]: ../../../crates/metis-web/src/epoch.rs
[panel-ax]: ../../../crates/metis-platform/src/native/controls/accessibility.rs#L25-L68
[dialog]: ../../../crates/metis-web/src/browser/dialog.rs
[paint]: ../../../crates/metis-platform/src/native/controls/paint.rs
[themes]: ../../../crates/metis-frontend/src/presentation/theme.rs
[catalog]: ../../../crates/metis-ui-lang/src/catalog.rs
[cache]: ../../../crates/metis-frontend/src/presentation/cache.rs
[dom]: ../../../crates/metis-web/src/dom_cache.rs
[cli]: ../../../crates/metis-cli/src/commands.rs
[canvas]: ../../../crates/metis-web/src/canvas/surface.rs
[readme]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/README.md
[select]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-text/src/engine/shaper/face_select.rs
[cluster]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-text/src/engine/shaper/cluster_map.rs
[bidi]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-text/src/engine/bidi.rs
[delete]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-edit/src/replace.rs#L5-L37
[emoji]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-edit/src/tests.rs#L362-L378
[rows]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-el/src/el/virtual_rows/builders.rs#L46-L75
[forced]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-runtime/src/runtime/commit/measure.rs#L10-L30
[timeline]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-devtools/src/tooling/headless/timeline.rs
[hello]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/examples/hello/src/main.rs
[ime]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-edit/src/ime.rs
[mount]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-el/src/el/layout_watch.rs#L611-L664
[generation]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-el/src/memo/retained.rs
[machine]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-core/src/machine.rs
[tabs]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-headless/src/tabs.rs
[roving]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-headless/src/roving.rs
[audit]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-runtime-a11y/src/a11y/audit/mod.rs
[spring]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-motion/src/spring.rs
[tokens]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-core/src/tok.rs
[gallery]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/examples/kit-gallery/src/stories.rs
[i18n]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-i18n/src/lib.rs
[why]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-runtime/src/runtime/commit/why.rs
[measure]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-runtime/src/runtime/commit/measurement.rs
[blame]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-ref/src/blame.rs
[doctor]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-cli/src/doctor.rs
[new]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-cli/src/new.rs
[window]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-window/src/lib.rs
[ios]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-host/src/platform/target_hooks/ios.rs
[android]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-host/src/platform/target_hooks/android.rs
[mirror]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-runtime-a11y/src/runtime/web/a11y/patch.rs
[hook]: https://github.com/anomalyco/rune/blob/d72137dd89095dedbe59e677477ad34992bc52a0/crates/rune-shell/src/system_material/macos/views.rs#L37-L45
