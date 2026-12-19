"""Generate Spinfetch reliefs from simplified contours. Run in the project root."""
from pathlib import Path
from subprocess import check_output


def path(d):
    return f'<path fill-rule="evenodd" d="{d}"/>'


def repeat(d, n):
    return ''.join(f'<g transform="rotate({360*i/n} 50 50)">{path(d)}</g>'
                   for i in range(n))


def ring(radius, width):
    return f'<circle cx="50" cy="50" r="{radius}" fill="none" stroke="black" stroke-width="{width}"/>'


def draw(name, *parts):
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" '
           'viewBox="-6 -6 112 112">' + ''.join(parts) + '</svg>')
    png = check_output(['rsvg-convert'], input=svg.encode())
    mask = check_output(['magick', 'png:-', '-alpha', 'extract', '-resize',
                         '128x128!', '-depth', '8', 'gray:-'], input=png)
    data = check_output(['target/icons', '--mask'], input=mask)
    assert len(data) == 128 * 128
    Path(f'target/fields/rare-{name}.sdf').write_bytes(data)


draw('peppermint', ring(47, 5),
     repeat('M50 50 Q26 27 44 3 L65 5 Q42 23 50 50', 6))
draw('tinfoilhat',
     path('M17 33 L47 1 54 3 81 33 Z M39 26 L49 8 46 26 Z'),
     path('M13 29 H87 V35 H13 Z'),
     path('M29 39 H71 Q70 56 82 71 L88 89 73 79 Q71 91 50 94 '
          'Q29 91 27 79 L12 89 18 71 Q30 56 29 39 Z '
          'M34 51 Q34 37 46 43 Q51 47 46 56 L37 58 Z '
          'M66 51 Q66 37 54 43 Q49 47 54 56 L63 58 Z '
          'M33 62 Q50 52 67 62 L50 71 Z M37 69 Q50 84 63 69 Q69 90 50 89 Q31 90 37 69'),
     path('M39 55 Q40 44 45 53 Z M55 53 Q60 44 61 55 Z'),
     path('M16 91 L25 84 37 94 28 98 Z M84 91 L75 84 63 94 72 98 Z'))
draw('sourcemage', path(
    'M6 22 Q12 15 26 15 C34 5 50 8 56 22 Q79 48 78 71 L91 87 82 85 '
    'L84 95 64 87 55 71 42 79 21 79 38 73 44 66 Q19 50 26 25 Z '
    'M29 19 Q35 14 42 18 Q37 25 29 19 Z '
    'M42 34 Q66 47 71 68 Q54 55 42 34 Z'))
draw('lfs', ring(35, 10), repeat('M43 14 L44 1 H56 L57 14 Z', 8),
     path('M25 67 Q23 19 50 19 Q77 19 75 67 L50 78 Z '
          'M31 49 C30 29 47 27 47 47 L45 52 32 56 Z '
          'M69 49 C70 29 53 27 53 47 L55 52 68 56 Z '
          'M29 62 Q50 45 71 62 L50 72 Z'),
     path('M37 53 Q38 38 43 51 Z M57 51 Q62 38 63 53 Z'))
draw('absolute', path('M13 17 H60 V65 H13 V37 H48 V28 H13 Z M25 47 H48 V55 H25 Z '
                      'M67 11 H83 V65 H67 Z M11 72 H60 V86 H11 Z M67 72 H83 V86 H67 Z'))
draw('academix', path('M5 80 L43 4 H57 L95 80 81 83 71 62 H29 L19 83 Z '
                      'M35 50 H65 L50 18 Z'),path('M45 42 L50 31 55 42 Z'))
draw('antix', path('M4 13 Q38 -1 64 44 Q79 67 78 92 L68 96 Q56 41 4 13 Z'),
     path('M9 85 L41 46 49 56 25 89 Z M56 28 Q76 9 94 19 L67 40 Z'))
draw('archbang', path('M50 3 L94 88 Q50 61 6 88 Z M44 29 L57 23 53 56 47 61 Z '
                      'M44 69 A6 6 0 1 1 56 69 A6 6 0 1 1 44 69'))
draw('archman', path('M50 3 L76 59 65 54 89 84 67 72 A19 19 0 1 0 33 72 L9 84 '
                     'L38 30 49 37 40 23 Z'),
     path('M50 54 L54 64 65 64 56 71 60 82 50 75 40 82 44 71 35 64 46 64 Z'))
draw('aryalinux', path('M9 83 L31 23 V83 Z M37 13 H48 V83 H37 Z M55 13 H67 V83 H55 Z '
                       'M74 72 H91 V83 H70 Z'))
draw('backbox', path('M25 10 H90 V74 L74 90 H10 V25 Z M30 19 H81 V70 L70 81 H19 V30 Z'))
draw('blackarch', path('M46 7 H54 V23 H63 V29 H54 V68 L50 95 46 68 V29 H37 V23 H46 Z'),
     path('M42 33 L8 89 40 76 V66 L26 72 Z M58 33 L92 89 60 76 V66 L74 72 Z'))
draw('bodhi', ring(44, 8),path('M17 17 C29 36 21 83 62 70 L39 39 70 62 C91 25 43 35 17 17 Z '
                               'M60 66 L66 60 86 87 Z'))
draw('bunsenlabs', path('M49 1 C21 24 21 49 33 72 Q32 51 44 40 C63 63 42 84 45 99 '
                        'C103 40 48 35 49 1 Z'))
draw('calculate', path('M8 16 H92 L50 91 Z M21 23 H79 L50 75 Z'),path('M32 30 H68 L50 61 Z'))
draw('condres', path('M28 52 Q31 12 74 9 L85 12 Q89 45 57 59 Q53 46 28 52 Z'),
     path('M39 55 Q40 44 45 53 Z M55 53 Q60 44 61 55 Z'),
     path('M16 91 Q6 60 34 56 Q68 52 52 80 Q43 95 16 91 Z M26 83 Q49 84 49 65 Q24 60 26 83'))
draw('kaos', path('M42 95 Q-3 31 24 14 Q44 8 34 35 Q27 58 42 95'),
     path('M42 82 C24 44 58 -2 82 15 Q95 25 72 34 Q46 45 42 82'),
     path('M49 72 Q65 32 97 70 Q76 62 49 72'))
draw('korora', path('M28 52 Q31 11 76 8 H91 V23 Q89 49 63 58 Q56 38 28 52 Z'),
     path('M9 89 V74 C9 42 58 40 58 67 Q57 89 30 89 Z'))
draw('linuxlite', path('M23 18 L46 2 65 17 53 54 63 65 52 63 65 83 50 71 38 77 '
                       'L25 53 36 56 23 43 Z M44 54 L50 15 37 47 44 65 Z'),
     path('M61 75 L92 78 72 81 78 94 65 83 51 92 Z'))
draw('netrunner', path('M4 40 L95 9 66 96 45 58 Z M25 41 L79 24 50 50 Z'))
draw('pisilinux', path('M10 15 L37 24 Q50 18 63 24 L90 15 85 47 Q94 80 50 91 '
                       'Q6 80 15 47 Z M20 47 Q42 39 44 63 Q22 65 20 47 Z '
                       'M80 47 Q58 39 56 63 Q78 65 80 47 Z M39 67 H61 L50 78 Z'))
draw('pureos',ring(45,5),path('M16 25 H84 V75 H16 Z M23 32 H77 V68 H23 Z'))
draw('rosa',path('M17 43 Q17 17 43 17 H84 V58 Q84 84 58 84 H17 Z '
                 'M26 43 Q26 26 43 26 H69 Q58 54 26 67 Z M35 75 Q64 63 75 35 V57 Q75 75 57 75 Z'))
draw('salentos',path('M50 2 L89 24 50 46 11 24 Z M8 30 L46 52 V97 L8 74 Z '
                     'M92 30 L54 52 V97 L92 74 Z'))
