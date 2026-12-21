#!/usr/bin/env python3
"""Gera assets/icon.ico do Perin sem depender de biblioteca de imagem.

O desenho é o mouse da prévia, simplificado: corpo escuro com borda
roxa, roda verde-azulada e ponto de luz. Gerar por código mantém o
repositório só com texto e o ícone sempre igual ao do aplicativo.
"""

import struct
from pathlib import Path


def pixel(x: int, y: int, size: int):
    # Coordenadas normalizadas de 0 a 1.
    u, v = x / size, y / size
    # Corpo do mouse: elipse vertical.
    du, dv = (u - 0.5) / 0.30, (v - 0.5) / 0.44
    d = du * du + dv * dv
    if d > 1.0:
        return (0, 0, 0, 0)
    if d > 0.82:
        return (0, 191, 166, 255)  # borda roxa
    # Roda.
    if abs(u - 0.5) < 0.045 and 0.16 < v < 0.36:
        return (0, 194, 168, 255)
    # Botão de DPI.
    if abs(u - 0.5) < 0.07 and 0.42 < v < 0.48:
        return (0, 194, 168, 255)
    # Ponto de luz.
    if (u - 0.5) ** 2 + (v - 0.70) ** 2 < 0.006:
        return (94, 234, 212, 255)
    return (27, 32, 48, 255)


def ico_bytes(size: int = 256) -> bytes:
    # ICO com bitmap 32 bits, linhas de baixo para cima, BGRA.
    rows = bytearray()
    for y in range(size - 1, -1, -1):
        for x in range(size):
            r, g, b, a = pixel(x, y, size)
            rows += bytes((b, g, r, a))
    mask = bytes(((size + 31) // 32) * 4 * size)
    header = struct.pack(
        "<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, len(rows) + len(mask), 0, 0, 0, 0
    )
    image = header + bytes(rows) + mask
    directory = struct.pack("<HHH", 0, 1, 1)
    entry = struct.pack(
        "<BBBBHHII",
        0 if size >= 256 else size,
        0 if size >= 256 else size,
        0,
        0,
        1,
        32,
        len(image),
        len(directory) + 16,
    )
    return directory + entry + image


def main() -> None:
    destino = Path(__file__).resolve().parent.parent / "assets" / "icon.ico"
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_bytes(ico_bytes())
    print(f"ícone gerado em {destino}")


if __name__ == "__main__":
    main()
