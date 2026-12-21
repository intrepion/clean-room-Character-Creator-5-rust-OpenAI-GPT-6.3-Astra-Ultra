# ADR 2 · Ownership of a project and delivery copies

Accepted 2026-12-21 for milestone 1.

Treat the editable project as authoritative. Use a bounded replay with checkpoints, independent variation histories, file backups on native hosts and separate durable project storage on the web. Never select a winning divergent revision from timestamps. Preserve a separate copy when the expected revision differs.

The alternative of persisting only a generated mesh loses parameter choices and reversible history. A required account prevents disconnected work. Keep service deployment independent.

Use binary glTF 2.0 for interchange. Embed the shared fine-grain PNG. Store spatial variation as linear vertex colors, split material primitives by surface type, and export normals, metric positions and UV coordinates. Set metalness to zero. The [GLB specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#glb-file-format-specification) allows external references, so the [standalone test](../../scripts/interchange/check.mjs) checks actual resource storage and a second application imports the file in offline mode. A consumer must support vertex colors multiplied by the base color map. Studio lighting, temporary clay shading, camera and comparison state stay local.
