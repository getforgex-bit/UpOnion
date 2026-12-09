# Dirección de arte de UpOnion

El mundo es un cuaderno de materiales ensamblados a mano. Los recortes de pared tienen un borde oscuro y una sección visible. Los portales parecen sellos pegados sobre la hoja. El mismo dibujo de cebolla se usa en portada y en partida. Comparte silueta, capas, ojos, brote, raíces y rayado de lápiz. Cada nivel usa el material indicado por el core y lo presenta como una hoja del cuaderno con un margen ilustrado propio.

## Paleta y tipografía

| Uso | Colores |
| --- | --- |
| Fondo neutro y paneles | Papel `#f8f4ea` y sombra de papel `#efe6da` |
| Texto e incisos | Tinta `#2f2a26` y tinta suave `#6e5f52` |
| Identidad de la cebolla | Tinta ciruela `#542a46`, piel `#ad638a`, capas `#e5a6b5` y núcleo crema `#f7dec4` |
| Acentos | Oliva `#6b7a4b`, arena `#e0cfa0` y rosa `#c99a96` |
| Puntería e impactos de perfecto a flojo | Oliva oscuro `#465826`, mostaza `#6c6925`, ocre `#805626` y rosa oscuro `#8b464a` |

Usa `system-ui, sans-serif` para cifras de portal, controles y textos de apoyo. Los puntos flotantes usan Georgia en negrita con respaldo serif del sistema para evocar las anotaciones a mano. El contorno claro de estos textos los mantiene legibles encima de madera, cartón y paredes. La portada y la navegación usan Kalam, con la fuente y su licencia OFL en el proyecto. [Licencia de Kalam](../../web/assets/fonts/kalam/LICENSE)

## Trazo y siluetas

- Paredes con borde de 1,35 px CSS. Combina el rayado fino junto al canto con pequeñas marcas claras dentro del recorte. El contorno varía de forma estable entre el 79 % y el 105 % del semigrosor en cada lado según `styleSeed`. Conserva los extremos del segmento y las aperturas del recorrido.
- El bulbo completo tiene un diámetro nominal de al menos 46 px CSS. Los sellos tienen al menos 52 px CSS de diámetro y el cañón, 114 px CSS de ancho. Cada cebolla muestra un núcleo y un anillo por capa. Al perder capas, se ve un corte más pequeño, con el núcleo crema aún visible. El rayado corto sigue los bordes irregulares de las capas. El ápice se orienta según la normal de la superficie al adherirse. Los ojos grandes y la sonrisa permanecen derechos durante el movimiento. Ocho tintas y cuatro marcas junto a la raíz permiten distinguir hasta 32 cebollas activas. Una cebolla conserva su combinación durante toda su vida activa. La silueta se gira por separado para que los ojos conserven su orientación.
- El sello de capas es redondo, ciruela y marcado con arcos y `+cantidad`. El sello de clonación es angular, oliva y marcado con dos siluetas y `×factor`. La forma y el signo distinguen ambos portales aun si sus colores se perciben de manera similar.
- El cañón de inicio usa piel ciruela, boca negra y base de madera. La tira de la capa desprendida conserva el perfil curvo del recorte de cebolla.
- El icono de instalación lleva la cebolla ciruela sobre papel. Su variante enmascarable mantiene el bulbo dentro del área segura, sobre un fondo opaco que llega a las esquinas. [Originales vectoriales](../../web/assets/world)

## Materiales en orden de ascenso

| Soporte | Papel | Textura y borde | Dibujo en el margen |
| --- | --- | --- | --- |
| Papel higiénico | `#efe7dc` | Punteado en relieve y línea perforada. El recorte tiene canto fibroso, tostado claro. | Nubes y perforaciones cosidas. |
| Papel blanco | `#fffdf7` | Fibra fina y aire entre marcas. El recorte lleva tinta gris cálida. | Ramitas prensadas y canto rasgado. |
| Papel rayado | `#f6efe3` | Guías horizontales azules cada 30 px. Canto gris azulado. | Plumillas y marcas de renglón. |
| Doble raya | `#f3e6dc` | Pares de guías rosadas. Canto con marcas diagonales rojas. | Lazos de tinta y dobles guías. |
| Cuadriculado | `#ecebe3` | Cuadrícula verde apagado de 24 px con canto seccionado. | Bocetos poligonales y líneas de construcción. |
| Milimetrado | `#e3e6dc` | Cuadrícula auxiliar de 8 px y principal de 40 px. Trama verde densa en el canto. | Trazados de coordenadas y ejes. |
| Papel kraft | `#cfa57a` | Fibra larga, clara y oscura sobre papel marrón. Rayado oblicuo en el recorte. | Paquetes atados y bordes de envoltorio. |
| Cartón corrugado | `#b88c62` | Canales verticales alternando luz y sombra. Muescas cortas en la sección. | Pliegues y crestas de cartón. |
| Cartulina | `#d9b3c8` | Fibra violeta de grano irregular y canto de ciruela. | Estrellas recortadas y esquinas de cartulina. |
| Papel de acuarela | `#e8d8c4` | Lavados dispersos de ciruela y verde. Canto malva apagado. | Aguadas malva, gotas verdes y manchas de pigmento. |
| Corcho | `#c4a080` | Células ocre irregulares con alto y bajo relieve. Canto oscuro punteado. | Mosaicos de corcho y cantos quebrados. |
| Lienzo | `#e0d8c4` | Trama cruzada fina con pinceladas suavemente visibles. Marcas de urdimbre en el canto. | Puntadas cruzadas y bordado. |
| Madera | `#a97b56` | Veta continua con nudos y líneas de grabado. Canto marrón oblicuo. | Anillos de veta y muescas talladas. |

En el último 40 % de cada banda, el soporte siguiente queda a la vista desde arriba a través de un borde rasgado. Al cambiar de banda se disipa una última fibra. La textura y el grano horneado en las teselas siguen la cámara a escala reducida. Los bordes de las páginas combinan pigmento, dibujos marginales y pequeñas fibras de grafito. Pasada la madera, se sigue el orden que indique el snapshot.

## Movimiento y rendimiento

- La guía punteada de puntería sale de cada cebolla adherida y toma el color de su precisión. Los impactos elevan los puntos durante unos 690 ms. El rasgado de capa cae y gira durante 540 ms.
- Las capas y los clones nuevos llevan una pequeña ráfaga de tinta. Una reserva produce un sello punteado y una pérdida deja una marca rosa apagado. Los efectos duran menos de un segundo y se anclan en el mundo.
- Con `prefers-reduced-motion` se omite el desplazamiento del fondo, la rotación y las estelas de lápiz en vuelo, además de la fibra residual de cambio de material. El feedback queda anclado en su sitio y desaparece por fundido breve.
- Se precalculan hasta cuatro texturas a la densidad de píxel del dispositivo. Las teselas se copian alineadas al píxel durante el desplazamiento. La geometría de paredes, márgenes y sprites tiene cachés acotadas. La ilustración del siguiente soporte aparece junto con su propio margen al rasgarse la hoja. Las pegatinas SVG se cargan con la aplicación. El renderer usa el tamaño de pantalla en píxeles CSS y redibuja a la densidad del dispositivo.

## Escenas de referencia

La portada y la partida se capturaron en Chromium a 412 × 915. [Portada](screens/ui-menu.png) · [Partida con clones](screens/ui-clones.png)

Capturas de materiales con el HUD oculto: [Cañón de inicio](screens/ascent.png) · [Ocho cebollas y sellos](screens/clones.png) · [Núcleo expuesto](screens/lowlayers.png) · [Madera y transición al kraft](screens/late.png)

[Lámina comparativa de los trece niveles](screens/niveles.jpg), capturada con la misma escena de prueba para apreciar el cambio de soporte.
