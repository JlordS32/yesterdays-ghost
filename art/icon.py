import sys
from PIL import Image, ImageDraw

ghost = Image.open(sys.argv[1]).convert("RGBA")
ghost = ghost.crop(ghost.getchannel("A").point(lambda a: 255 if a > 2 else 0).getbbox())


def icon(size):
    big = 1024
    tile = Image.new("RGBA", (big, big))
    draw = ImageDraw.Draw(tile)
    draw.rounded_rectangle((0, 0, big - 1, big - 1), radius=230, fill=(22, 26, 58, 255))
    if size >= 32:
        draw.rounded_rectangle((18, 18, big - 19, big - 19), radius=214, outline=(73, 86, 150, 255), width=22)
    tall = int(big * (0.86 if size < 32 else 0.78))
    mark = ghost.resize((round(ghost.width * tall / ghost.height), tall), Image.LANCZOS)
    tile.alpha_composite(mark, ((big - mark.width) // 2, (big - tall) // 2))
    return tile.resize((size, size), Image.LANCZOS)


images = [icon(s) for s in (16, 24, 32, 48, 64, 256)]
images[-1].save(sys.argv[2], sizes=[i.size for i in images], append_images=images[:-1])
