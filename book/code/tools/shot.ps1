# Turns frame dumps written by the tests (SILT_SHOTS) into PNG images.
# Usage: ./tools/shot.ps1 -Dir target/shots -Names play_140,arena
param([string]$Dir,[string[]]$Names)
Add-Type -AssemblyName System.Drawing
$cw=8;$ch=16
$font=New-Object System.Drawing.Font('MS Gothic',12,[System.Drawing.FontStyle]::Regular,[System.Drawing.GraphicsUnit]::Pixel)
$Dir=(Resolve-Path $Dir).Path
foreach($n in $Names){
 $l=[IO.File]::ReadAllLines("$Dir\$n.txt"); $w,$h=$l[0].Split(' ')|%{[int]$_}
 $b=New-Object System.Drawing.Bitmap ($w*$cw),($h*$ch); $g=[System.Drawing.Graphics]::FromImage($b)
 $late=@()
 for($i=0;$i -lt $w*$h;$i++){ $p=$l[$i+1].Split(' '); $x=($i%$w)*$cw; $y=[Math]::Floor($i/$w)*$ch
  $bg=New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml('#'+$p[2])); $g.FillRectangle($bg,$x,$y,$cw,$ch); $bg.Dispose()
  $c=[Convert]::ToInt32($p[0],16)
  if($c -eq 0x20 -or $c -eq 0){continue}
  $fg=New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml('#'+$p[1]))
  if($c -eq 0x2580){$g.FillRectangle($fg,$x,$y,$cw,$ch/2)}else{$late+=,@([string][char]$c,$fg,$x,$y)}
 }
 foreach($t in $late){$g.DrawString($t[0],$font,$t[1],[single]($t[2]-2),[single]($t[3]+1))}
 $b.Save("$Dir\$n.png"); $g.Dispose(); $b.Dispose()
}
