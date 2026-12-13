# Postavi Android APK -> target\release\apk\ShaderLab.apk
$sdk = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_HOME = $sdk
$env:ANDROID_SDK_ROOT = $sdk
$ndk = (Get-ChildItem "$sdk\ndk" | Where-Object { $_.Name -like '27.*' } | Select-Object -First 1).FullName
$env:ANDROID_NDK_ROOT = $ndk
$env:ANDROID_NDK_HOME = $ndk
$env:CARGO_APK_RELEASE_KEYSTORE = "$PSScriptRoot\keystore\shaderlab.jks"
# Heslo je v keystore\password.txt (slozka keystore se na GitHub neposila)
$env:CARGO_APK_RELEASE_KEYSTORE_PASSWORD = (Get-Content "$PSScriptRoot\keystore\password.txt" -Raw -ErrorAction Stop).Trim()
cargo apk2 build --release
Copy-Item "$PSScriptRoot\target\release\apk\ShaderLab.apk" "$PSScriptRoot\ShaderLab.apk" -Force
Write-Host "Hotovo: $PSScriptRoot\ShaderLab.apk" -ForegroundColor Green
