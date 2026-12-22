# Milestone 2 · Face and fabric

These paired screenshots compare the [previous portrait release](portraits.md) at `c727fa9` with the renderer at `9829921`. The left image is the previous release. Both panels show the same saved character in the studio, with the same pose, lighting, camera actions and crop. Only the captions and cropping were added. The subsequent change at `4102ba2` fixes rigged export weights.

![Robin before and after, three-quarter portrait](evidence/surfaces/Robin-left.jpg)

## Inspect the details

| View | What to look for |
| --- | --- |
| [Gale](evidence/surfaces/Gale-front.jpg) · [Nose and mouth](evidence/surfaces/Gale-nose.jpg) | Cheek and brow transitions, shaded openings under the nasal rim, the corners of the mouth and fine furrows across the lips |
| [Open eyes](evidence/surfaces/Robin-eyes.jpg) · [Blink](evidence/surfaces/Robin-blink.jpg) | The tear duct at the inner corner, reflection across the iris, lower tear rim and how lashes follow the lid |
| [Launch character](evidence/surfaces/Default-front.jpg) · [Hairline](evidence/surfaces/Default-roots.jpg) · [Robin's part](evidence/surfaces/Robin-roots.jpg) | Fine hairs at the forehead, exposed scalp along the part and curved highlights |
| [Jacket](evidence/surfaces/Robin-upper.jpg) · [Knit](evidence/surfaces/Gale-upper.jpg) | Collar and shoulder seams, folds at the armholes, pocket openings, zipper teeth and the open pull ring |
| [Standing](evidence/surfaces/Robin-body.jpg) · [Reach](evidence/surfaces/Gale-reach.jpg) · [Full editor](evidence/surfaces/Robin-studio.jpg) | Silhouette, sleeve attachment, trouser folds and detail at normal working scale |

## Repeat the comparison

Use a fresh profile in the [web studio](https://intrepion.github.io/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/). For local builds follow the [web instructions](web.md) at each revision. Captures used Chromium with software WebGPU on Linux ARM64 at 1540 × 1110 CSS pixels and 1.25 display scale.

1. Use the launch character or save [Robin](../fixtures/studies/Robin.sitterlight), [Gale](../fixtures/studies/Gale.sitterlight), [Eden](../fixtures/studies/Eden.sitterlight) or [Linden](../fixtures/studies/Linden.sitterlight) locally. Choose **Open project**, select the file and choose **Open as separate copy**.
2. Leave the light on Studio and projection on perspective. Try **Full body** and **Reach**. Return to **Rest**. For each detail start with **Front** and **Portrait**. Use the zoom buttons, then focus the viewport and press the keys below.
3. Switch to **Clay material** to inspect geometry without the complexion. Try **Blink** in the eye view. Save the project, close the tab, disconnect and reopen it. Download the project again and compare the files. Export a rigged GLB through the file menu.

| Detail | Zoom | Shift + arrow | Arrow |
| --- | --- | --- | --- |
| Front | In twice | Up twice | — |
| Three-quarter | In 3 | Up 2 | Left 4 |
| Eyes | In 5 | Up 3 | — |
| Hairline | In 4 | Up 6 | Right 3 |
| Nose and mouth | In 4 | Down 1 | Right 1 |
| Jacket or knit | Out 2 | Down 7 | Right 1 |

## Portability

All five projects produced identical saved bytes across the two releases and after offline reopening. The following rigged downloads passed the independent validator with zero errors and warnings. A regression test covers the rounded neck weight that caused the first launch-character export to fail validation.

| Character | Previous bytes | Current bytes | Current triangles |
| --- | ---: | ---: | ---: |
| Launch | 24,747,004 | 25,650,656 | 321,888 |
| Robin | 29,399,056 | 30,576,732 | 373,760 |
| Gale | 29,521,996 | 30,016,420 | 355,050 |
| Eden | 24,747,008 | 25,650,660 | 321,888 |
| Linden | 23,372,116 | 23,866,536 | 287,760 |

Saved controls are portable. Reopening a project uses the current geometry. Keep a prior GLB if exact old vertex order or appearance matters. The new studio skin, cloth and reflection effects depend on the shader and lighting. In other viewers the geometry, colors and packed materials travel with the GLB, but the lighting can look different. Hair is still built in grouped locks, the skin uses approximate scattering and cloth folds follow the rig without collision simulation. See the [rendering decision](adr/0005-face-and-fabric.md), [measurements](measurements.md#facial-and-fabric-detail) and [test notes](testing.md#face-and-fabric).
