# Draws the Lavaro volcano mark (no background tile, fully transparent) and writes icon.png and logo.png (512)
# and lavaro.ico (all Windows sizes). The same shapes are drawn by Canvas::logo in src/gfx.rs.
Add-Type -AssemblyName System.Drawing
$dir = $PSScriptRoot
function C($h, $a = 255) { [Drawing.Color]::FromArgb($a, [Convert]::ToInt32($h.Substring(0,2),16), [Convert]::ToInt32($h.Substring(2,2),16), [Convert]::ToInt32($h.Substring(4,2),16)) }
$Mountain = 4,92,17,84,24,68,30,51,40,57,60,57,70,51,76,68,83,84,96,92,98,94,96,96,93,96,65,96,35,96,7,96,4,96,2,94,4,92
# Fire from the crater, and lava that bends to the right like an L.
$Lava = 35,54,27,44,27,33,35,21,37,29,40,33,44,34,43,22,47,11,58,3,56,14,60,20,63,27,65,31,65,34,64,37,68,35,70,31,70,26,76,37,74,47,65,54,59,59,57,62,58,68,59,76,69,79,82,83,90,86,88,91,80,91,60,92,44,90,42,75,41,66,42,60,35,54
function Shape($pts, $x, $y, $k) {
  $p = New-Object Drawing.Drawing2D.GraphicsPath
  $a = for ($i = 0; $i -lt $pts.Count; $i += 2) { New-Object Drawing.PointF (($x + $pts[$i] * $k), ($y + $pts[$i+1] * $k)) }
  $p.AddBeziers([Drawing.PointF[]]$a); $p.CloseFigure(); $p
}
function Round($x, $y, $w, $r) {
  $p = New-Object Drawing.Drawing2D.GraphicsPath; $d = 2 * $r
  $p.AddArc($x, $y, $d, $d, 180, 90); $p.AddArc($x+$w-$d, $y, $d, $d, 270, 90)
  $p.AddArc($x+$w-$d, $y+$w-$d, $d, $d, 0, 90); $p.AddArc($x, $y+$w-$d, $d, $d, 90, 90); $p.CloseFigure(); $p
}
function Lin($y0, $y1, $a, $b) { New-Object Drawing.Drawing2D.LinearGradientBrush ((New-Object Drawing.PointF 0,$y0), (New-Object Drawing.PointF 0,$y1), $a, $b) }
function Icon($size, [switch]$Tight) {
  $n = 1024; $small = $size -le 32
  $b = New-Object Drawing.Bitmap $n, $n; $g = [Drawing.Graphics]::FromImage($b); $g.SmoothingMode = 'AntiAlias'
  # Latar dibiarkan transparan: hanya gunungnya, tanpa kotak.
  $k = if ($small -or $Tight) { 10.2 } else { 8.6 }
  $x = 512 - 50 * $k; $y = 512 - 49.5 * $k
  $g.FillPath((Lin ($y+50*$k) ($y+97*$k) (C 'f0384f') (C '8e1463')), (Shape $Mountain $x $y $k))
  $g.FillPath((Lin ($y+2*$k) ($y+92*$k) (C 'ffe05a') (C 'ff5a2b')), (Shape $Lava $x $y $k))
  # turunkan setengah demi setengah supaya tepi tetap halus
  $cur = $b
  while ($cur.Width -gt $size) {
    $s = [math]::Max($size, [int]($cur.Width / 2)); $o = New-Object Drawing.Bitmap $s, $s
    $h = [Drawing.Graphics]::FromImage($o); $h.InterpolationMode = 'HighQualityBicubic'; $h.PixelOffsetMode = 'HighQuality'; $h.CompositingMode = 'SourceCopy'
    $h.DrawImage($cur, (New-Object Drawing.Rectangle 0,0,$s,$s)); $h.Dispose(); $cur = $o
  }
  $cur
}
(Icon 512).Save("$dir\icon.png", [Drawing.Imaging.ImageFormat]::Png)
(Icon 512 -Tight).Save("$dir\logo.png", [Drawing.Imaging.ImageFormat]::Png)
$sizes = 16, 20, 24, 32, 40, 48, 64, 128, 256
$png = foreach ($s in $sizes) { $ms = New-Object IO.MemoryStream; (Icon $s).Save($ms, [Drawing.Imaging.ImageFormat]::Png); , $ms.ToArray() }
$out = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $out
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count); $at = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
  $q = [byte]($sizes[$i] % 256); $w.Write($q); $w.Write($q); $w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]32)
  $w.Write([uint32]$png[$i].Length); $w.Write([uint32]$at); $at += $png[$i].Length
}
$png | ForEach-Object { $w.Write([byte[]]$_) }
[IO.File]::WriteAllBytes("$dir\lavaro.ico", $out.ToArray())
