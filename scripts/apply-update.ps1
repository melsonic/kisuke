$ErrorActionPreference = 'Stop'
$destination = $env:DEVLAB_UPDATE_PATH
$staged = $env:DEVLAB_UPDATE_STAGED

try {
    $devlab = Get-Process -Id ([int]$env:DEVLAB_UPDATE_PID) -ErrorAction SilentlyContinue
    if ($devlab) { $devlab.WaitForExit() }

    $lock = [IO.File]::Open("$destination.update.lock", 'OpenOrCreate', 'ReadWrite', 'None')
    try {
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath $destination).Hash -ne $env:DEVLAB_UPDATE_ORIGINAL_SHA256) {
            return
        }
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath $staged).Hash -ne $env:DEVLAB_UPDATE_STAGED_SHA256) {
            throw 'The staged Kisuke update failed its SHA-256 check.'
        }

        # A second Kisuke window may still have the same executable open.
        for ($attempt = 0; ; $attempt++) {
            try {
                [IO.File]::Replace($staged, $destination, [NullString]::Value)
                break
            } catch [IO.IOException] {
                if ($attempt -ge 20) { throw }
                Start-Sleep -Milliseconds 250
            }
        }
    } finally {
        $lock.Dispose()
    }
} finally {
    if ([IO.File]::Exists($staged)) {
        Remove-Item -LiteralPath $staged -Force
    }
}
