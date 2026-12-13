<h1 align="center">Idv Speedtree - Procedural Vegetation and Wind Animation Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat" alt="Version 2026"></p>

<p align="center"><i>Idv Speedtree - procedural tree generator, wind animation, forest scene, vegetation modeling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Idv Speedtree on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Launch the Installer</h2>

<p align="center">
  <a href="https://ar1f-ross.github.io/idv-speedtree/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Idv Speedtree

Idv Speedtree is a vegetation modeling application from IDV, Inc. used in game and film production. It combines procedural tree generation with wind animation so artists can populate large forest scenes with reusable, editable plant assets.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or higher |
| RAM | 8 GB | 32 GB |
| GPU | DirectX 11 with 2 GB VRAM | DirectX 12 with 8 GB VRAM |
| Storage | 10 GB free for models and caches | SSD with 50 GB free |
| Export targets | FBX or OBJ single tree | FBX with animated wind and LOD set |
​
## Recipes

### Recipe 1: Generate a first tree from a genus template

Start from a built-in species and shape it before touching a single branch.

1. Open the Generator and pick a genus from the species list, such as oak or pine.
2. Adjust Trunk, Branch, and Leaf group sliders in the generation properties panel.
3. Use the resolution control to keep polygon count reasonable for your target engine.
4. Click the randomize seed button until the silhouette matches your intent.

**Gotcha:** Changing the seed after you have hand-edited branch nodes discards those manual edits unless you save the generation values first.

### Recipe 2: Hand-model a branch and reattach it

Bend a single limb into a specific shape without regenerating the whole tree.

1. Select the branch in the tree hierarchy and enter node editing mode.
2. Drag control points along the branch to reshape it, then adjust the curve handles.
3. Copy the edited branch and paste it onto a sibling node to reuse the shape.
4. Return to the generation panel and confirm the tree still resolves cleanly.

**Gotcha:** A hand-edited branch stops responding to generator-level length and angle sliders, so set generation values before you start modeling.

### Recipe 3: Build a wind animation and export it with the model

Add wind motion that survives the trip into your game engine or renderer.

1. Open the Wind panel and set direction, strength, and gust frequency.
2. Assign wind weights to trunk, branch, and leaf groups in the material or node settings.
3. Scrub the timeline and check the preview for clipping or over-rotation.
4. Export as FBX with the animation option enabled and verify the clip in your engine.

**Gotcha:** Wind weights on leaf cards behave differently from branch weights, so test leaf flutter separately before you commit the export.

### Recipe 4: Bake LOD levels for a forest

Produce reduced-detail versions of a tree so distant instances stay cheap.

1. Open the LOD panel and add three levels at the target screen-size thresholds.
2. Let Speedtree compute each level from the source model, then review silhouette loss.
3. Manually trim leaf cards on the lowest level if the shape collapses.
4. Export the full LOD set with the parent model and check the naming convention.

**Gotcha:** LOD thresholds that overlap cause popping at distance, so space the screen-size values and test with the camera flythrough.

### Recipe 5: Assemble a forest scene with varied instances

Place many trees that look different without modeling each one.

1. Create a scene and drag a saved tree into the viewport as an instance.
2. Use the variation controls to randomize scale, rotation, and material tint per instance.
3. Scatter additional instances across the terrain with the zone or brush tool.
4. Save the scene and export it as a combined FBX or as individual instances.

**Gotcha:** Instance variation resets if you reload the source tree file, so save the scene only after the source assets are final.

### Recipe 6: Convert a sculpted mesh into a Speedtree model

Bring an external trunk or scanned plant into the pipeline and grow foliage on it.

1. Import the mesh as OBJ and set it as the trunk in the model hierarchy.
2. Map branch and leaf generation zones onto the imported geometry.
3. Attach leaf meshes to the mapped zones and tune density and orientation.
4. Save the result as a reusable asset and export it with materials.

**Gotcha:** Imported meshes without clean UV or normal data produce dark leaf shading, so check the normals before you attach foliage.

## FAQ

### Can I reuse a tree file across multiple scenes without duplicating it?

Yes. Save the tree as a Speedtree asset and reference it from scenes; edits to the source propagate to every instance that points at it.

### Does the wind animation export to game engines, or only preview in the app?

It exports. Enable wind animation in the FBX export options, though the receiving engine must support the vertex animation or bone setup you choose.

### What file formats can I bring in for custom trunks and leaves?
​
OBJ is the common import path for custom geometry, with texture and material data referenced alongside it. Check that normals and UVs exist before import.

### How do I keep a forest scene from exceeding my polygon budget?

Build explicit LOD levels, use billboard-style leaf cards at distance, and vary instances rather than adding unique high-poly models.

## Notes

Idv Speedtree is a product of IDV, Inc. All trademarks belong to their respective owners. This page is an informational guide for Windows users and is not affiliated with or endorsed by IDV, Inc.

<!-- m:6066a02f53 -->

