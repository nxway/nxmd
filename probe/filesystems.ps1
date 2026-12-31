$ErrorActionPreference='Stop'
if(!$IsWindows -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){ throw 'Disposable runner only' }
python -u probe/defensive.py
if($LASTEXITCODE){throw 'Review retained security checks'}
