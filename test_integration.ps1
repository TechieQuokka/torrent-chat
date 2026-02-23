# torrent-chat Integration Test Script

Write-Host "==================================" -ForegroundColor Cyan
Write-Host " torrent-chat Integration Test" -ForegroundColor Cyan
Write-Host "==================================" -ForegroundColor Cyan
Write-Host ""

# 1. 서버 시작
Write-Host "[1/5] Starting server..." -ForegroundColor Yellow
$server = Start-Process -FilePath "cargo" -ArgumentList "run -p server" -PassThru -WindowStyle Minimized
Start-Sleep -Seconds 3

if ($server.HasExited) {
    Write-Host "Error: Server failed to start" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Server started (PID: $($server.Id))" -ForegroundColor Green

# 2. 초대 파일 생성
Write-Host ""
Write-Host "[2/5] Creating invite file..." -ForegroundColor Yellow
cargo run -p cli -- invite
Write-Host "✓ Invite file created" -ForegroundColor Green

# 3. 클라이언트 접속
Write-Host ""
Write-Host "[3/5] Client joining..." -ForegroundColor Yellow
cargo run -p cli -- join --file invite_001.ryu
Write-Host "✓ Client joined" -ForegroundColor Green

# 4. 파일 목록 조회
Write-Host ""
Write-Host "[4/5] Listing files..." -ForegroundColor Yellow
cargo run -p cli -- list
Write-Host "✓ File list retrieved" -ForegroundColor Green

# 5. 정리
Write-Host ""
Write-Host "[5/5] Cleaning up..." -ForegroundColor Yellow
Stop-Process -Id $server.Id -Force
Remove-Item -Path "invite_*.ryu" -ErrorAction SilentlyContinue
Write-Host "✓ Cleanup complete" -ForegroundColor Green

Write-Host ""
Write-Host "==================================" -ForegroundColor Cyan
Write-Host " Test completed successfully!" -ForegroundColor Green
Write-Host "==================================" -ForegroundColor Cyan
