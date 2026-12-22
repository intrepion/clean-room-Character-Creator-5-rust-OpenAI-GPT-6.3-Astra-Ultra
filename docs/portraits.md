# Milestone 2 · Matched character studies

These are screenshots from the shipping Wasm editor in Chromium with software WebGPU on Linux ARM64. The left side uses the 491eaf3 baseline, the right uses 3a7fcbe. Every pair uses identical project bytes, pose, light and camera actions. Each panel is an equal crop of a browser screenshot with a label. No beauty filters or painted corrections were applied.

## Inspect the changes

| Study | Look for |
| --- | --- |
| [Robin, three-quarter](evidence/realism/Robin-angle.jpg) · [front](evidence/realism/Robin-front.jpg) | Parted hair, flyaways, the depth of both eyelids, the cheek below the eye and a softer lip border |
| [Gale, front](evidence/realism/Gale-front.jpg) · [three-quarter](evidence/realism/Gale-angle.jpg) | Separate curls, orbital and brow creases, specular breakup on the cheek, and changes in the shadow under the chin |
| [Launch character, profile](evidence/realism/Default-profile.jpg) | Nasal bridge and tip, upper lip, ear rim, inner folds and nape |
| [Robin, full body](evidence/realism/Robin-body.jpg) | Shoulder width, the continuous front of the trousers, shaped knees, relaxed hands and shoes |
| [Gale, Reach](evidence/realism/Gale-reach.jpg) | Sleeve attachment, shoulder volume, neck and raised hand |

Full-window captures of [Robin](evidence/realism/Robin-studio.jpg) and [Gale](evidence/realism/Gale-studio.jpg) show the normal editor framing. The light controls, pose menu and measurements are live in the [studio](https://intrepion.github.io/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/).

## Reproduce

1. Save either [Robin](../fixtures/studies/Robin.sitterlight) or [Gale](../fixtures/studies/Gale.sitterlight) locally. Open the editor, choose **Open project**, select the file, then choose **Open as separate copy**. For the profile use a fresh project.
2. Leave the light at Studio and the camera in perspective. Select **Full body** for the standing figure or select **Reach** in the pose list. Return to **Rest**. Choose **Portrait** and press the zoom-in button twice. With the viewport focused, press Shift + Up twice to raise the camera centre. Press Right four times for three-quarter or choose **Profile**. Click **Clay material** to separate silhouette and relief from pigmentation.
3. Save the project, wait for the offline worker, close the tab and reopen the same URL offline. Download the project again, preview **Smile** and use the project menu to export a rigged GLB. The preview leaves the saved project and neutral export pose intact.
4. For matching framing use a 1540 × 1110 CSS viewport at device scale 1.25 with a fresh browser context per study. The portrait and full-body comparisons share the same crop on each revision. Backend, font rasterization and GPU differences can change pixels across machines.

## Observations

The default character and all four saved studies reopened offline with byte-identical downloads before and after the update. Their project fingerprints also matched between versions. Native render-only replay reproduced each of the four fixture fingerprints. The Khronos validator reported zero errors or warnings on each rigged download.

| Study | Rigged bytes | Triangles |
| --- | ---: | ---: |
| Robin | 29,399,056 | 369,626 |
| Gale | 29,521,996 | 352,628 |
| Default | 24,747,004 | 319,178 |
| Eden | 24,747,008 | 319,178 |
| Linden | 23,372,116 | 285,338 |

Linux desktop verification exercised editing, undo, redo, saving, reopening, the full figure, GLB export, creating a separate variation, changing skin, and comparing. Slow software rendering exposed a stale panel after switching tabs. The editor now computes click targets from the current controls. The X11 harness checks the actual saved commands and frame changes.

The studies still show stylization. Hair is made from strips and can intersect the collar. Fine eyelid patches and hems can reveal seams at extreme settings. In an external viewer the material response and lighting will differ. See [the rendering decision](adr/0004-portrait-lighting.md) for costs and limits.
