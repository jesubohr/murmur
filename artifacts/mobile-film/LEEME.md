# Murmur para Android

Ambos videos duran 24 segundos y se reproducen a 60 fotogramas por segundo. La voz de Fish Audio S3 Pro procede de la edición en español para escritorio. En score_es.py se eliminan la vacilación y la corrección final para obtener «Hola, Sam, nos vemos a las dos». El archivo voz.wav contiene la toma original. La música y los efectos conservan la edición de Android en inglés.

Extrae el contenido en artifacts/mobile-film dentro del proyecto. Usa Windows con uv, FFmpeg, FFprobe y OpenGL 3.3. Conserva el archivo local ../murmur-film/media/liquid-flame.wav y los recursos de mobile, desktop y web. Ejecuta .\build-es.ps1 desde PowerShell. El proceso vuelve a generar ambos archivos MP4 en esta carpeta y guarda las hojas de revisión en work.

La interfaz es una recreación animada con datos de ejemplo. El icono procede de mobile/icon.png y el paisaje de web/img/meadow.webp. Las fuentes están en desktop/src/ui. La animación, la mezcla y los efectos se adaptaron del video original de Murmur.

Música de Of Far Different Nature, Liquid Flame, CC0 1.0. https://opengameart.org/content/liquid-flame
