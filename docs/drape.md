# Milestone 2 · Hair, anatomy and garment motion

Compare the [previous release](surfaces.md) at `a5d07f2` on the left with `f951940` on the right. These are captures of the working editor using the same projects, cameras, poses and light settings. The crops and labels are for comparison. Later changes consolidated a vertex packing function, raised coverage floors and recorded evidence.

![Robin with a softer hair part, deeper eyelid folds and revised cheeks and chin](evidence/drape/Robin-front.jpg)

## Where to look

| View | What changes |
| --- | --- |
| [Robin's part](evidence/drape/Robin-roots.jpg) · [Gale's curls](evidence/drape/Gale-crown.jpg) · [Linden's short cut](evidence/drape/Linden-crop.jpg) | Fine hairs break up the outline. Highlights follow the direction of each lock. The long cut is fuller on one side of the part. |
| [Gale from the front](evidence/drape/Gale-front.jpg) · [Three-quarter view](evidence/drape/Gale-left.jpg) · [Skin](evidence/drape/Gale-detail.jpg) | Look at the brow and lower lid, the rim of each nostril, the cheek beside the mouth and the edge of the chin. Side lighting picks up fine creases and pores. |
| [Launch character](evidence/drape/Default-front.jpg) · [Back with hair shaved](evidence/drape/Default-nape.jpg) | The upper eyelid covers more of the outer eye. The back of the skull flows into the neck and the ear has a more distinct inner fold. |
| [Jacket at rest](evidence/drape/Robin-rest.jpg) · [Reach](evidence/drape/Robin-lift.jpg) · [Open arms](evidence/drape/Robin-open.jpg) · [Turned knit](evidence/drape/Gale-openangle.jpg) | Follow the armhole up to the shoulder, then down the diagonal tension lines to the hem. Reach lifts one side, while Open arms pulls on both. |

![The upper side seam and jacket hem follow Robin's raised arm](evidence/drape/Robin-lift.jpg)

## Repeat it

1. Open the [web editor](https://intrepion.github.io/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/) with fresh site data or [run a local build](web.md). Keep the launch character or download a project for [Robin](../fixtures/studies/Robin.sitterlight), [Gale](../fixtures/studies/Gale.sitterlight), [Linden](../fixtures/studies/Linden.sitterlight) or [Eden](../fixtures/studies/Eden.sitterlight). Use **Open project** and **Open as separate copy**.
2. Choose a pose first. Start each view with **Front** and **Portrait** in perspective under Studio light. Use the zoom buttons, then focus the viewport. Each arrow moves one step. For the rear view choose **Hair** and **Shaved** first and **Back** last.
3. Switch to clay to check the cheek, brow and jaw without the pigment. Return to color, change Studio to Side, and orbit to see the reflection move. Try Rest, Reach and Open arms with the jacket and knit. Reset the framing after each pose change.
4. Save a project, close the tab and reopen it offline. Save again and compare the two files. Choose Smile and export a rigged GLB from the file menu. It opens at rest with Blink and Smile available as expression targets.

| View | Zoom | Shift + arrow | Arrow |
| --- | --- | --- | --- |
| Front | In 2 | Up 2 | — |
| Three-quarter | In 3 | Up 2 | Left 4 |
| Part | In 4 | Up 6 | Right 3 |
| Crown | In 3 | Up 6 | Left 4 |
| Short cut | In 3 | Up 4 | Right 4 |
| Skin | In 5 | — | Right 1 |
| Jacket or knit | Out 2 | Down 7 | None for front, Left 5 for turned |
| Nape | In 2 | Down 1 | — |

The [full editor](evidence/drape/Robin-studio.jpg) and detail views use Chromium on Linux ARM64 with software WebGPU, a 1540 × 1110 CSS viewport and 1.25 display scale.

## What travels with the character

All five project files matched byte for byte across releases and after offline reopening. Both the browser downloads and independently generated native rigged GLBs passed the Khronos validator with zero errors and warnings. Sizes below are from the browser downloads.

| Character | Previous bytes | Current bytes | Current triangles |
| --- | ---: | ---: | ---: |
| Launch | 25,650,656 | 26,101,948 | 324,912 |
| Robin | 30,576,732 | 32,449,424 | 389,944 |
| Gale | 30,016,420 | 30,664,964 | 356,480 |
| Eden | 25,650,660 | 26,101,948 | 324,912 |
| Linden | 23,866,536 | 23,886,404 | 287,760 |

Both GLB formats pack surface grain, hair and garment maps. A rigged GLB carries joint weights. The pose-specific folds, skin highlights and soft shadows are studio effects. The grouped hairs still show strip edges up close. Skin scattering is approximate and clothing can intersect hair in some poses. Keep an old export if you need its exact appearance or vertex order. The project format is unchanged. See the [decision](adr/0006-strands-and-drape.md), [measurements](measurements.md#strands-and-garment-motion) and [verification notes](testing.md#strands-and-garment-motion).
