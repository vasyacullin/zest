# Build the debug APK with the Android EditText and accessibility bridge.
param(
    [ValidateSet("x86_64","arm64-v8a")][string]$Abi="x86_64",
    [switch]$SkipRust,
    [switch]$NativeTheme,
    [switch]$TestOnly
)
$ErrorActionPreference="Stop"
function Invoke-AndroidBuildTool {
    param([string]$Tool,[string[]]$Parameters)
    & $Tool @Parameters
    if ($LASTEXITCODE) {throw "$Tool failed ($LASTEXITCODE)"}
}
Push-Location "$PSScriptRoot/../.."
try {
    $sdk=$env:ANDROID_HOME
    $platform="$sdk/platforms/android-35/android.jar"
    $tools="$sdk/build-tools/35.0.0"
    $jdk="$env:JAVA_HOME/bin"
    $java="crates/zest-platform/android/org/zestui/ZestActivity.java"
    $triple=if($Abi -eq "x86_64"){"x86_64-linux-android"}else{"aarch64-linux-android"}
    if(!$SkipRust -and !$TestOnly){
        $rustArgs=@("ndk","-t",$Abi,"--platform","26","build","--locked","-p","zest-android","--lib")
        if($NativeTheme){ $rustArgs+=@("--features","native-theme") }
        Invoke-AndroidBuildTool cargo $rustArgs
    }
    $target=(cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).target_directory
    $base="$target/android-native"
    $out="$base/$Abi"
    if($TestOnly){
        $java="demos/android/tests/TestJournal.java"
        $out="$base/tests"
    }
    $stage="$out/stage"
    foreach($dir in @("$out/classes","$stage/lib/$Abi")){[void][IO.Directory]::CreateDirectory($dir)}
    Invoke-AndroidBuildTool "$jdk/javac.exe" @("--release","8","-classpath",$platform,"-encoding","UTF-8","-d","$out/classes",$java)
    Invoke-AndroidBuildTool "$jdk/jar.exe" @("cf","$out/bridge.jar","-C","$out/classes",".")
    Invoke-AndroidBuildTool "$tools/d8.bat" @("--min-api","26","--lib",$platform,"--output",$stage,"$out/bridge.jar")
    if($TestOnly){
        Invoke-AndroidBuildTool "$tools/aapt2.exe" @("link","-I",$platform,"--manifest","demos/android/tests/AndroidManifest.xml","-o","$out/raw.apk")
        Invoke-AndroidBuildTool "$jdk/jar.exe" @("uf","$out/raw.apk","-C",$stage,"classes.dex")
    }else{
        Invoke-AndroidBuildTool "$tools/aapt2.exe" @("compile","--dir","demos/android/res","-o","$out/res.zip")
        Invoke-AndroidBuildTool "$tools/aapt2.exe" @("link","-I",$platform,"--manifest","demos/android/AndroidManifest.xml","-A","assets/fonts/licenses","-o","$out/raw.apk","$out/res.zip")
        Copy-Item -LiteralPath "$target/$triple/debug/libzest_android.so" -Destination "$stage/lib/$Abi/"
        Invoke-AndroidBuildTool "$jdk/jar.exe" @("uf","$out/raw.apk","-C",$stage,"classes.dex","-C",$stage,"lib")
    }
    Invoke-AndroidBuildTool "$tools/zipalign.exe" @("-f","-P","16","4","$out/raw.apk","$out/aligned.apk")
    $key="$base/debug.keystore"
    if(!(Test-Path -LiteralPath $key)){
        Invoke-AndroidBuildTool "$jdk/keytool.exe" @("-genkeypair","-keystore",$key,"-storepass","android","-keypass","android","-alias","debug","-keyalg","RSA","-validity","3650","-dname","CN=Zest local debug")
    }
    $apk="$out/zest-journal.apk"
    if($TestOnly){$apk="$out/zest-test.apk"}
    Invoke-AndroidBuildTool "$tools/apksigner.bat" @("sign","--ks",$key,"--ks-pass","pass:android","--out",$apk,"$out/aligned.apk")
    Invoke-AndroidBuildTool "$tools/apksigner.bat" @("verify",$apk)
    Write-Output $apk
} finally { Pop-Location }
