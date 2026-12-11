# Postavi web verzi a spusti ji v lokalni siti. Na telefonu (stejna Wi-Fi) otevri vypsanou adresu.
trunk build --release --public-url ./
$ip = (Get-NetIPAddress -AddressFamily IPv4 | Where-Object { $_.IPAddress -like '192.168.*' -or $_.IPAddress -like '10.*' } | Select-Object -First 1).IPAddress
Write-Host "Na telefonu otevri: http://${ip}:8080" -ForegroundColor Green
python -m http.server 8080 --directory dist --bind 0.0.0.0
