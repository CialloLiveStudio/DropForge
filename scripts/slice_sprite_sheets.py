"""Post-process the generated v21 PNGs, then assemble checkerboard audits."""

from collections import deque
from pathlib import Path
from statistics import median

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageOps


ROOT = Path(__file__).resolve().parents[1]
RAW = ROOT / "target/raw_gen_v21"
ART = ROOT / "godot/assets/art_v21"
SHOWCASE = ROOT / "target/showcase_v21"
LANCZOS = Image.Resampling.LANCZOS
ENVIRONMENT = {
    "playfield_art_hd.png": (640, 584),
    "bridge_bg_hd.png": (720, 308),
    "cabinet_frame_hd.png": (720, 1040),
}
PROPS = {
    "prop_flipper.png": 256,
    "prop_bumper_idle.png": 192,
    "prop_bumper_lit.png": 192,
    "prop_swivel_cannon.png": 192,
    "prop_drop_target.png": 192,
    "prop_drop_pod.png": 192,
    "prop_slingshot.png": 192,
    "prop_ball_chrome.png": 160,
    "prop_siege_crystal.png": 192,
}
HEROES = ("alchemist", "berserker", "demolisher", "frost", "paladin", "sniper")
UNITS = ("archer", "cleric", "frost_mage", "lancer", "mortar", "shield", "storm", "striker")
ENEMIES = ("archer", "grunt", "heavy", "hound")
ANIMATED = [f"hero_{hero}" for hero in HEROES] + ["enemy_boss"]
# The third and fourth silhouettes overlap in x on these source sheets.
# Give the seam search the observed gutter rather than an empty column
# between a character and the tip of its own weapon.
OVERLAP_GUIDES = {
    "unit_cleric_sheet.png": 1080,
    "unit_lancer_sheet.png": 1147,
    "enemy_heavy_sheet.png": 1104,
}
BASELINE = "#FF2244"
FOOT_INSET = 8


def load(name):
    with Image.open(RAW / name) as source:
        return source.convert("RGBA")


def flood(mask, seed=None):
    """Select the true pixels connected to the seed or to any image edge."""
    if seed is None:
        padded = np.pad(mask, 1, constant_values=True)
        return flood(padded, (0, 0))[1:-1, 1:-1]
    result = np.zeros_like(mask)
    x, y = seed
    if not mask[y, x]:
        return result

    # Flood horizontal runs, with four-way connectivity between adjacent rows.
    # A run is visited once even if several runs in the neighboring rows touch it.
    changes = np.diff(np.pad(mask, ((0, 0), (1, 1))), axis=1)
    runs = [np.flatnonzero(row).reshape(-1, 2) for row in changes]
    visited = [np.zeros(len(row), dtype=bool) for row in runs]
    first = int(np.searchsorted(runs[y][:, 1], x, side="right"))
    queue = deque([(y, first)])
    visited[y][first] = True
    while queue:
        row, index = queue.popleft()
        left, right = runs[row][index]
        result[row, left:right] = True
        for neighbor in (row - 1, row + 1):
            if 0 <= neighbor < mask.shape[0]:
                spans = runs[neighbor]
                start = np.searchsorted(spans[:, 1], left, side="right")
                end = np.searchsorted(spans[:, 0], right)
                for adjacent in range(start, end):
                    if not visited[neighbor][adjacent]:
                        visited[neighbor][adjacent] = True
                        queue.append((neighbor, adjacent))
    return result


def cabinet_cutout(image):
    rgb = np.asarray(image.convert("RGB"), dtype=np.int16)
    width, height = image.size
    center = (width // 2, height // 2)
    distance = np.max(np.abs(rgb - rgb[center[1], center[0]]), axis=2)
    # Bound the flood inside the bezel while following the actual inner contour.
    eligible = np.zeros((height, width), dtype=bool)
    eligible[44:-44, 44:-44] = distance[44:-44, 44:-44] <= 16
    inside = flood(eligible, center)
    hole = Image.fromarray(inside.astype(np.uint8) * 255)
    # Feather inward so every pixel outside the connected dark area stays opaque.
    feather = hole.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.GaussianBlur(1.1))
    image.putalpha(ImageOps.invert(Image.fromarray(np.minimum(hole, feather))))
    return image


def environment_image(name, size):
    image = load(name)
    if name == "cabinet_frame_hd.png":
        return cabinet_cutout(image.resize(size, LANCZOS))
    centering = (0.5, 1.0) if name == "bridge_bg_hd.png" else (0.5, 0.5)
    return ImageOps.fit(image, size, LANCZOS, centering=centering)


def chroma_key(image, green, enemy=False):
    rgba = np.array(image)
    rgb = rgba[:, :, :3].astype(np.float32)
    red, g, blue = np.moveaxis(rgb, -1, 0)
    hue = np.asarray(image.convert("RGB").convert("HSV"))[:, :, 0].astype(np.int16)
    key = np.array((0, 255, 0) if green else (255, 0, 255), dtype=np.float32)
    distance = np.sqrt(np.sum((rgb - key) ** 2, axis=2))
    if green:
        reference = np.maximum(red, blue)
        excess = g - reference
        hue_error = np.abs(hue - 85)
    else:
        reference = g
        excess = np.minimum(red, blue) - reference
        hue_error = np.abs(hue - 212)

    screen = (distance < 119) & (excess > 103) & (hue_error <= 13)
    # Allow dimmer or mixed antialiasing colors only where the screen can reach them.
    transition = (distance < 231) & (excess > 37) & (hue_error <= 16)
    connected = flood(transition | screen)
    # Strong key colors also occur in enclosed gaps between limbs and props.
    # The tighter test here protects similarly colored costume details.
    enclosed = (distance < 85) & (excess > 140) & (hue_error <= 9)
    alpha = rgba[:, :, 3]
    alpha[(connected & screen) | enclosed] = 0
    soft = connected & ~screen & ~enclosed
    strength = np.clip((distance - 115) / 116, 0, 1)
    alpha[soft] = np.minimum(alpha[soft], np.rint(strength[soft] * 255).astype(np.uint8))
    alpha[alpha < 8] = 0

    # Clean partially keyed pixels and the immediate opaque side of the matte.
    clear = Image.fromarray((alpha == 0).astype(np.uint8) * 255)
    collar = np.asarray(clear.filter(ImageFilter.MaxFilter(11 if enemy else 7))) != 0
    hue_limit = 34 if enemy else 27
    spill = ((alpha < 255) | collar) & (hue_error <= hue_limit) & (excess > 0)
    if enemy:
        # Green spill also tints the interior of thin red-and-gold attack effects.
        spill |= (hue_error <= 30) & (excess > 52)
    spill &= alpha > 0
    if green:
        g[spill] = reference[spill]
    else:
        red[spill] = np.maximum(reference[spill], red[spill] - excess[spill])
        blue[spill] = np.maximum(reference[spill], blue[spill] - excess[spill])
    rgba[:, :, :3] = rgb.astype(np.uint8)
    rgba[alpha == 0] = 0
    return Image.fromarray(rgba)


def tight_crop(image):
    box = image.getchannel("A").getbbox()
    if box is None:
        raise ValueError("Empty foreground after keying")
    return image.crop(box)


def scaled(image, factor):
    return image.resize(tuple(max(1, round(length * factor)) for length in image.size), LANCZOS)


def prop_image(name, size):
    subject = tight_crop(chroma_key(load(name), green=name == "prop_siege_crystal.png"))
    subject = scaled(subject, (size - 8) / max(subject.size))
    canvas_size = tuple(length + 8 for length in subject.size) if name == "prop_flipper.png" else (size, size)
    canvas = Image.new("RGBA", canvas_size)
    canvas.paste(subject, tuple((whole - part) // 2 for whole, part in zip(canvas_size, subject.size)))
    return canvas


def overlap_seam(alpha, guide):
    """Find a low-alpha path through a gutter that bends around the artwork."""
    columns = np.arange(guide - 65, guide + 66)
    costs = (alpha[:, columns].astype(np.float32) / 255) * 40
    costs += np.abs(columns - guide) * 0.004
    backtrack = np.empty(costs.shape, dtype=np.int8)
    previous = costs[0]
    for row in range(1, alpha.shape[0]):
        options = np.stack((previous, np.r_[np.inf, previous[:-1]] + 0.08,
                            np.r_[previous[1:], np.inf] + 0.08))
        best = np.argmin(options, axis=0)
        backtrack[row] = np.array([0, -1, 1])[best]
        previous = costs[row] + options[best, np.arange(columns.size)]
    choice = int(np.argmin(previous))
    seam = np.empty(alpha.shape[0], dtype=np.int32)
    for row in range(alpha.shape[0] - 1, 0, -1):
        seam[row] = columns[choice]
        choice += int(backtrack[row, choice])
    seam[0] = columns[choice]
    return seam


def slice_poses(image, name):
    alpha = np.asarray(image.getchannel("A"))
    projection = np.count_nonzero(alpha >= 96, axis=0)
    # Average across neighboring columns so a one-pixel nick cannot win over a gutter.
    density = np.convolve(projection, np.ones(9) / 9, mode="same")
    left, right = np.flatnonzero(projection)[[0, -1]]
    span = right + 1 - left
    cuts = [0]
    for index in range(1, 4):
        expected = left + span * index / 4
        radius = span * 0.115
        candidates = np.arange(max(1, round(expected - radius)), min(image.width, round(expected + radius) + 1))
        # Distance breaks ties within empty gutters and prefers nearby valleys.
        score = density[candidates] + 6 * np.abs(candidates - expected) / radius
        cuts.append(int(candidates[np.argmin(score)]))
    cuts.append(image.width)
    guide = OVERLAP_GUIDES.get(name)
    if guide is None:
        return [tight_crop(image.crop((a, 0, b, image.height))) for a, b in zip(cuts, cuts[1:])]

    seam = overlap_seam(alpha, guide)
    print(f"  separated overlapping poses near column {guide}", flush=True)
    poses = [tight_crop(image.crop((a, 0, b, image.height))) for a, b in zip(cuts[:2], cuts[1:3])]
    left = np.arange(image.width)[None, :] < seam[:, None]
    for mask in (left & (np.arange(image.width) >= cuts[2]), ~left):
        pose = image.copy()
        pose.putalpha(Image.fromarray(np.where(mask, alpha, 0).astype(np.uint8)))
        poses.append(tight_crop(pose))
    return poses


def make_strips(names, size):
    groups = []
    for name in names:
        print(f"Slicing {name}", flush=True)
        enemy = name.startswith("enemy_")
        poses = slice_poses(chroma_key(load(name), green=enemy, enemy=enemy), name)
        groups.append((name, poses, median(pose.height for pose in poses)))

    # Raw walk and attack sheets often have different zoom. Normalize their
    # medians to one output height, with a group-wide limit to preserve wide poses.
    target_height = min(
        round(size * 0.86),
        *(height * min((size - 8) / pose.width, (size - FOOT_INSET - 4) / pose.height)
          for _, poses, height in groups for pose in poses),
    )
    strips = {}
    for name, poses, height in groups:
        strip = Image.new("RGBA", (size * 4, size))
        for index, pose in enumerate(poses):
            pose = tight_crop(scaled(pose, target_height / height))
            x = index * size + size // 2 - pose.width // 2
            y = size - FOOT_INSET - pose.height
            strip.paste(pose, (x, y))
        strips[name] = strip
    return strips


def checkerboard(size, square=12):
    width, height = size
    checker = (np.arange(height)[:, None] // square + np.arange(width) // square) % 2
    return Image.fromarray(np.where(checker, 207, 243).astype(np.uint8)).convert("RGB")


def environment_audit(environment, props):
    cell_width, cell_height, header = 340, 274, 27
    audit = Image.new("RGB", (cell_width * 3, cell_height * 4), "#30363b")
    draw = ImageDraw.Draw(audit)
    font = ImageFont.load_default(size=16)
    for index, (name, image) in enumerate((environment | props).items()):
        x = index % 3 * cell_width
        y = index // 3 * cell_height
        tile = checkerboard((cell_width - 8, cell_height - header - 4))
        preview = image.copy()
        preview.thumbnail((tile.width - 12, tile.height - 12), LANCZOS)
        tile.paste(preview, ((tile.width - preview.width) // 2, (tile.height - preview.height) // 2), preview)
        audit.paste(tile, (x + 4, y + header))
        draw.text((x + 8, y + 4), name, fill="white", font=font)
    return audit


def sprite_audit(strips):
    # A 2x reduction for heroes and bosses keeps the audit compact. Mark
    # the projected baseline after resizing so the line stays exactly one pixel.
    frame_max, header, margin = 160, 23, 6
    column_width = frame_max * 4 + margin * 2
    row_height = header + frame_max + margin
    audit = Image.new("RGB", (column_width * 2, row_height * ((len(strips) + 1) // 2)), "#30363b")
    draw = ImageDraw.Draw(audit)
    font = ImageFont.load_default(size=15)
    for index, (name, strip) in enumerate(strips.items()):
        x = index % 2 * column_width + margin
        y = index // 2 * row_height + header
        frame = strip.height if strip.height == 160 else strip.height // 2
        preview = strip.resize((frame * 4, frame), LANCZOS)
        tile = checkerboard((frame_max * 4, frame_max))
        offset = frame_max - frame
        tile.paste(preview, (0, offset), preview)
        audit.paste(tile, (x, y))
        draw.text((x, y - header + 3), name, fill="white", font=font)
        for divider in range(5):
            tick_x = x + min(divider * frame, frame * 4 - 1)
            draw.line((tick_x, y + offset, tick_x, y + offset + 5), fill="#454b51")
            draw.line((tick_x, y + frame_max - 3, tick_x, y + frame_max - 1), fill="#454b51")
        baseline = y + offset + (strip.height - FOOT_INSET) * frame // strip.height
        draw.line((x, baseline, x + frame * 4 - 1, baseline), fill=BASELINE)
    return audit


def verify_png(path, size):
    if path.stat().st_size == 0:
        raise ValueError(f"Empty file: {path}")
    with Image.open(path) as image:
        if image.format != "PNG" or image.size != size:
            raise ValueError(f"Unexpected format or size: {path}")
        image.verify()


def main():
    animations = [(tuple(f"{actor}_{action}.png" for action in ("walk", "attack")),
                   320 if actor == "enemy_boss" else 256) for actor in ANIMATED]
    units = [((f"{prefix}_{actor}_sheet.png",), 160)
             for prefix, actors in (("unit", UNITS), ("enemy", ENEMIES)) for actor in actors]
    expected = set(ENVIRONMENT) | set(PROPS) | {name for names, _ in animations + units for name in names}
    actual = {path.name for path in RAW.glob("*.png")}
    if actual != expected:
        raise ValueError(f"Raw PNG inventory mismatch. Missing: {sorted(expected - actual)}. Extra: {sorted(actual - expected)}.")

    environment = {name: environment_image(name, size) for name, size in ENVIRONMENT.items()}
    props = {name: prop_image(name, size) for name, size in PROPS.items()}
    strips = {}
    for names, size in animations + units:
        strips.update(make_strips(names, size))

    ART.mkdir(parents=True, exist_ok=True)
    SHOWCASE.mkdir(parents=True, exist_ok=True)
    for name, image in (environment | props | strips).items():
        image.save(ART / name)
        verify_png(ART / name, image.size)
    audits = {
        "00_art_audit_env_and_props.png": environment_audit(environment, props),
        "00_art_audit_spritesheets.png": sprite_audit(strips),
    }
    for name, image in audits.items():
        image.save(SHOWCASE / name)
        verify_png(SHOWCASE / name, image.size)
    print(f"Verified {len(expected)} art PNGs and {len(audits)} audit PNGs.")


if __name__ == "__main__":
    main()
