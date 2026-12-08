"""Import transparent or chroma-keyed character PNGs for Godot."""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

DEST = Path(__file__).resolve().parents[1] / "godot/assets/sprites_hd"
MAGENTA = (255, 0, 255)
GREEN = (0, 255, 0)


def remove_background(im, key):
    rgb = np.array(im.convert("RGB"), dtype=np.int16)
    edges = np.concatenate((rgb[0], rgb[-1], rgb[:, 0], rgb[:, -1]))
    # Sample the supplied key near the edges to account for backdrop color drift.
    samples = edges[np.max(np.abs(edges - key), axis=1) <= 80]
    background = np.median(samples, axis=0).astype(np.int16) if len(samples) else key
    delta = np.abs(rgb - background)
    if key == MAGENTA:
        # Cyan highlights can raise green substantially where they blend into
        # magenta. Give that channel more latitude in the feathering range.
        delta[:, :, 1] = delta[:, :, 1] * 2 // 3
    distance = np.max(delta, axis=2)
    clear_distance = 22
    opaque_distance = 105

    # A passable border outside the image seeds all four edges in one flood fill.
    candidates = (distance < opaque_distance).astype(np.uint8)
    mask = Image.fromarray(np.pad(candidates, 1, constant_values=1)).copy()
    ImageDraw.floodfill(mask, (0, 0), 2)

    # For off-key backdrops, seed enclosed gaps from a solid patch of the
    # sampled color. Exact-key images use only the exterior flood fill.
    if np.max(np.abs(background - np.asarray(key))) > 3:
        near_background = distance <= clear_distance
        if key == MAGENTA:
            red, green, blue = rgb.transpose(2, 0, 1)
            near_background |= (distance <= 70) & (np.minimum(red, blue) - green >= 95)
        close = Image.fromarray((near_background * 255).astype(np.uint8))
        pockets = np.asarray(close.filter(ImageFilter.MinFilter(5))) != 0
        seeds = pockets & (np.asarray(mask)[1:-1, 1:-1] == 1)
        pixels = mask.load()
        for y, x in np.argwhere(seeds):
            if pixels[x + 1, y + 1] == 1:
                ImageDraw.floodfill(mask, (int(x) + 1, int(y) + 1), 2)

    connected = np.asarray(mask)[1:-1, 1:-1] == 2
    coverage = np.clip(
        (distance[connected] - clear_distance) / (opaque_distance - clear_distance),
        0, 1,
    )
    alpha = np.full(distance.shape, 255, dtype=np.uint8)
    alpha[connected] = np.rint(255 * coverage).astype(np.uint8)
    fringe = (alpha > 0) & (alpha < 255)
    red, green, blue = rgb[fringe].T
    if key == MAGENTA:
        # Lower the shared magenta component while preserving red/blue separation.
        excess = np.maximum(np.minimum(red, blue) - green, 0)
        red, blue = red - excess, blue - excess
    else:
        green = np.minimum(green, np.maximum(red, blue))
    rgb[fringe] = np.column_stack((red, green, blue))
    result = Image.fromarray(rgb.astype(np.uint8))
    result.putalpha(Image.fromarray(alpha))
    return result


def sprite_canvas(im, sprite_id, box, logical_height):
    im = im.crop(box)
    if sprite_id == "enemy_boss":
        size = 320
    elif sprite_id.startswith("hero_"):
        size = 256
    elif sprite_id.startswith(("unit_", "enemy_")):
        size = 128
    else:
        # Keep the existing sizing for manifest entries outside these families.
        height = logical_height * 4
        width = max(1, round(im.width * height / im.height))
        canvas = Image.new("RGBA", (max(height, width + width % 2), height))
        canvas.alpha_composite(
            im.resize((width, height), Image.Resampling.LANCZOS),
            ((canvas.width - width) // 2, 0),
        )
        return canvas

    margin = round(size * 0.05)
    scale = (size - 2 * margin) / max(im.size)
    width, height = (max(1, round(side * scale)) for side in im.size)
    canvas = Image.new("RGBA", (size, size))
    canvas.alpha_composite(
        im.resize((width, height), Image.Resampling.LANCZOS),
        ((size - width) // 2, size - margin - height),
    )
    return canvas


def write_sheet(path):
    sprites = sorted(DEST.glob("*.png"))
    if not sprites:
        return

    cell, label, gap, check = 320, 24, 12, 16
    columns = min(4, len(sprites))
    rows = (len(sprites) + columns - 1) // columns
    tile = Image.new("RGBA", (cell, cell), "#e1e1e1")
    tile_draw = ImageDraw.Draw(tile)
    for y in range(0, cell, check):
        for x in range(0, cell, check):
            if (x // check + y // check) % 2:
                tile_draw.rectangle((x, y, x + check - 1, y + check - 1), fill="#a0a0a0")
    sheet = Image.new(
        "RGBA", (columns * (cell + gap) + gap, rows * (cell + label + gap) + gap), "#24262a"
    )
    draw = ImageDraw.Draw(sheet)
    for index, sprite in enumerate(sprites):
        row, column = divmod(index, columns)
        x = gap + column * (cell + gap)
        y = gap + row * (cell + label + gap)
        sheet.paste(tile, (x, y))
        with Image.open(sprite) as raw:
            im = raw.convert("RGBA")
        im.thumbnail((cell, cell), Image.Resampling.LANCZOS)
        sheet.alpha_composite(im, (x + (cell - im.width) // 2, y + cell - im.height))
        draw.text((x + cell // 2, y + cell + label // 2), sprite.name, fill="white", anchor="mm")
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.convert("RGB").save(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--sheet", type=Path, help="write a labeled checkerboard preview")
    args = parser.parse_args()
    if not args.source.is_dir():
        parser.error("source must be a folder")
    entries = {
        spec.get("hd_id", spec["id"]): spec["logical_height"]
        for spec in json.loads((DEST / "manifest.json").read_text(encoding="utf-8"))
    }
    for src in sorted(args.source.glob("*.png")):
        if src.stem.startswith(("hero_", "unit_", "enemy_")):
            entries.setdefault(src.stem, None)

    imported = missing = 0
    for sprite_id, logical_height in entries.items():
        name = sprite_id + ".png"
        src = args.source / name
        if not src.is_file():
            print("Missing", sprite_id)
            missing += 1
            continue
        with Image.open(src) as raw:
            im = raw.convert("RGBA")
        alpha = im.getchannel("A")
        if alpha.getextrema()[0] == 255:
            if sprite_id.startswith("enemy_"):
                im = remove_background(im, GREEN)
            elif sprite_id.startswith(("hero_", "unit_")):
                im = remove_background(im, MAGENTA)
            else:
                parser.error(f"{name} needs a transparent background")
            alpha = im.getchannel("A")
        box = alpha.getbbox()
        if box is None or alpha.getextrema()[0] == 255:
            parser.error(f"{name} needs visible art on a transparent background")
        sprite_canvas(im, sprite_id, box, logical_height).save(DEST / name)
        print("Imported", sprite_id)
        imported += 1
    print(f"Imported {imported} sprite(s), missing {missing}.")
    if args.sheet:
        write_sheet(args.sheet)


if __name__ == "__main__":
    main()
