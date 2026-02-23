# Torrent-Chat CLI 사용 가이드

P2P 채팅 및 파일 공유를 위한 분산형 채팅 애플리케이션입니다.

## 목차
- [소개](#소개)
- [설치](#설치)
- [빠른 시작](#빠른-시작)
- [명령어 레퍼런스](#명령어-레퍼런스)
- [사용 시나리오](#사용-시나리오)
- [설정](#설정)
- [문제 해결](#문제-해결)

## 소개

Torrent-Chat은 P2P 파일 공유 기능이 통합된 분산형 채팅 시스템입니다. 중앙 서버가 멤버 관리와 조정을 담당하며, 실제 파일 전송은 피어 간 직접 연결로 이루어집니다.

### 주요 기능
- 🔐 **안전한 인증**: 1회용 초대 토큰 + 세션 키 기반 인증
- 💬 **실시간 채팅**: 그룹 내 모든 멤버에게 실시간 메시지 전송
- 📁 **P2P 파일 공유**: HTTP 기반 청크 전송으로 대용량 파일 공유
- 🔄 **자동 재접속**: 세션 키 자동 저장으로 간편한 재접속
- ❤️ **Heartbeat 모니터링**: 5분 타임아웃으로 연결 상태 관리
- 👥 **멤버 관리**: 최대 16명까지 그룹 참여 가능

## 설치

### 필수 요구사항
- Rust 1.70 이상
- Cargo

### 빌드

```bash
# 저장소 클론
git clone <repository-url>
cd torrent-chat

# Release 빌드
cargo build --release

# 실행 파일 위치
# - 서버: target/release/torrent-chat-server
# - 클라이언트: target/release/torrent-chat
```

## 빠른 시작

### 1. 서버 시작

```bash
# 서버 실행 (기본 포트 3000)
./target/release/torrent-chat-server
```

**출력 예시:**
```
INFO Starting torrent-chat server
INFO Group ID: af260ba5c7d5f9b83162a8c7350e77c1
INFO Server listening on 127.0.0.1:3000
```

### 2. 초대 파일 생성

```bash
# 초대 파일 생성
torrent-chat invite
```

**출력 예시:**
```
초대 파일 생성 완료: invite_001.ryu
멤버에게 이 파일을 전달하세요.
※ 1회용입니다. 1명만 사용 가능합니다.
```

### 3. 그룹 참여

```bash
# 초대 파일로 접속
torrent-chat join --file invite_001.ryu
```

**출력 예시:**
```
✓ Welcome! Your nickname: #Mason
✓ Session key: 539dc220ec11015e684578f2c125c496980ff28803328ccfeefa84f1f7dcf158
✓ Session key saved for auto-reconnect
```

### 4. 파일 공유

```bash
# 파일 공유
torrent-chat share --file myfile.zip
```

**출력 예시:**
```
File shared: myfile.zip
P2P file server running on 0.0.0.0:4000
새 파일 공유됨: myfile.zip (1.2 MB)
```

## 명령어 레퍼런스

### Server Commands

#### `host`
서버를 호스팅합니다.

```bash
torrent-chat host [--port <PORT>]
```

**옵션:**
- `--port <PORT>`: 서버 포트 (기본값: 3000)

**예시:**
```bash
torrent-chat host --port 8080
```

---

### Authentication Commands

#### `invite`
새로운 멤버를 초대하기 위한 초대 파일(.ryu)을 생성합니다.

```bash
torrent-chat invite
```

**동작:**
- 서버에 토큰 발급 요청
- 초대 파일 생성 (invite_001.ryu)
- 파일에는 서버 주소, 그룹 ID, 1회용 토큰 포함

**주의사항:**
- ⚠️ 초대 파일은 1회용입니다
- ⚠️ 한 명만 사용 가능합니다
- ⚠️ 사용된 토큰은 즉시 폐기됩니다

---

#### `join`
초대 파일을 사용하여 그룹에 참여합니다.

```bash
torrent-chat join --file <FILE>
```

**인자:**
- `--file <FILE>`: 초대 파일 경로 (.ryu)

**동작:**
1. 초대 파일 읽기 및 파싱
2. 서버에 인증 요청 (토큰 사용)
3. 세션 키 발급 받기
4. 세션 키를 `~/.torrent-chat.json`에 자동 저장
5. 닉네임 부여 (랜덤, 예: #Mason)

**예시:**
```bash
torrent-chat join --file invite_001.ryu
```

---

#### `rejoin`
세션 키를 사용하여 재접속합니다.

```bash
torrent-chat rejoin --session <SESSION_KEY>
```

**인자:**
- `--session <SESSION_KEY>`: 이전에 발급받은 세션 키

**동작:**
1. 세션 키로 재인증 요청
2. 기존 닉네임으로 재접속
3. 업데이트된 세션 키 자동 저장

**예시:**
```bash
torrent-chat rejoin --session 539dc220ec11015e684578f2c125c496...
```

**팁:**
- 세션 키는 `~/.torrent-chat.json`에 자동 저장됩니다
- 재접속 시 수동으로 입력하거나, 저장된 키를 활용할 수 있습니다

---

### File Sharing Commands

#### `share`
파일 또는 디렉토리를 그룹에 공유합니다.

```bash
# 파일 공유
torrent-chat share --file <FILE>

# 디렉토리 내 모든 파일 공유
torrent-chat share --dir <DIRECTORY>
```

**인자:**
- `--file <FILE>`: 공유할 파일 경로
- `--dir <DIRECTORY>`: 공유할 디렉토리 경로

**동작:**
1. P2P 파일 서버 시작 (포트 4000)
2. 파일 ID 생성 및 등록
3. 서버에 파일 정보 전송 (이름, 크기, P2P 주소)
4. 그룹 멤버들에게 파일 공유 알림

**예시:**
```bash
# 단일 파일 공유
torrent-chat share --file document.pdf

# 디렉토리 공유
torrent-chat share --dir ./photos
```

**주의사항:**
- P2P 파일 서버가 백그라운드에서 실행됩니다
- 파일을 제공하려면 프로그램을 계속 실행해야 합니다
- 포트 4000이 방화벽에서 허용되어야 합니다

---

#### `list`
현재 공유 중인 파일 목록을 조회합니다.

```bash
torrent-chat list
```

**출력 예시:**
```
공유 파일 목록
─────────────────────────────────────
[1] movie.mp4   1.5 GB   피어: 3
[2] document.pdf   2.3 MB   피어: 1
[3] photo.jpg   450.2 KB   피어: 2
─────────────────────────────────────
```

**정보:**
- 파일 이름
- 파일 크기 (자동 포맷: B/KB/MB/GB)
- 현재 피어 수 (파일을 제공 중인 멤버 수)

---

#### `download`
공유된 파일을 P2P로 다운로드합니다.

```bash
torrent-chat download --id <FILE_ID> [--output <DIRECTORY>]
```

**인자:**
- `--id <FILE_ID>`: 다운로드할 파일 ID
- `--output <DIRECTORY>`: 저장할 디렉토리 (기본값: ./downloads)

**동작:**
1. 서버에서 파일 정보 및 피어 목록 조회
2. 파일을 256KB 청크로 분할
3. 각 청크를 피어로부터 다운로드
4. 청크 병합 및 파일 생성
5. 실시간 진행률 표시

**예시:**
```bash
# 기본 다운로드
torrent-chat download --id a1b2c3d4...

# 출력 디렉토리 지정
torrent-chat download --id a1b2c3d4... --output ~/Downloads
```

**출력 예시:**
```
Downloading: movie.mp4
Size: 1.5 GB
Peers: 3 peer(s)
Starting P2P download from 3 peer(s)...

Progress: 45.2%
```

**특징:**
- 피어 장애 시 자동으로 다른 피어 시도
- 청크 단위로 다운로드하여 메모리 효율적
- 실시간 진행률 표시

---

### Chat Commands

#### `send`
그룹에 채팅 메시지를 전송합니다.

```bash
torrent-chat send --message <MESSAGE>
```

**인자:**
- `--message <MESSAGE>`: 전송할 메시지

**예시:**
```bash
torrent-chat send --message "Hello, everyone!"
```

**주의:**
- 인증된 상태여야 합니다
- 모든 접속 중인 멤버에게 브로드캐스트됩니다

---

#### `listen`
그룹의 채팅 메시지를 실시간으로 수신합니다.

```bash
torrent-chat listen
```

**동작:**
1. WebSocket 연결 유지
2. 모든 메시지 실시간 수신
3. 4분마다 Heartbeat 전송 (연결 유지)

**출력 예시:**
```
[System] #Mason 입장
[#Alice] Hello everyone!
[#Bob] Hi there!
[System] 새 파일 공유됨: document.pdf (2.3 MB)
```

**종료:**
- `Ctrl+C`로 종료

---

### Server Management Commands

#### `status`
서버의 현재 상태를 조회합니다.

```bash
torrent-chat status
```

**출력 예시:**
```
서버 상태
─────────────────────────────────────
  전체 멤버:     5
  접속 중:       3
  공유 파일:     8
  가동 시간:     3600초
─────────────────────────────────────
```

**정보:**
- **전체 멤버**: 세션을 가진 모든 멤버 (최대 16명)
- **접속 중**: 현재 WebSocket으로 연결된 멤버
- **공유 파일**: 현재 공유 중인 파일 수
- **가동 시간**: 서버 시작 후 경과 시간 (초)

---

#### `members`
그룹의 모든 멤버 목록을 조회합니다.

```bash
torrent-chat members
```

**출력 예시:**
```
멤버 목록
─────────────────────────────────────
[1] #Mason  접속  (127.0.0.1:56789)
[2] #Alice  접속  (192.168.1.100:45123)
[3] #Bob    끊김  (192.168.1.101:45124)
─────────────────────────────────────
```

**정보:**
- 닉네임
- 접속 상태 (접속/끊김)
- IP 주소 및 포트

---

#### `stop`
서버를 종료합니다.

```bash
torrent-chat stop
```

**동작:**
1. 모든 클라이언트에게 종료 알림 전송
2. 서버 Graceful Shutdown 실행
3. 모든 연결 정리

**출력 예시:**
```
✓ Server is shutting down...
```

**주의:**
- 서버 종료 권한이 필요합니다 (현재는 모든 멤버 가능)
- 종료 후 모든 세션이 무효화됩니다

---

## 사용 시나리오

### 시나리오 1: 처음 그룹 만들기

```bash
# 1. 서버 시작
./target/release/torrent-chat-server

# 2. 첫 번째 멤버 초대
torrent-chat invite
# -> invite_001.ryu 생성

# 3. 초대 파일로 접속
torrent-chat join --file invite_001.ryu
# -> 세션 키 발급 및 저장

# 4. 채팅 수신 시작
torrent-chat listen
```

### 시나리오 2: 다른 멤버 초대

```bash
# 1. 새 초대 파일 생성
torrent-chat invite
# -> invite_001.ryu (또는 invite_002.ryu)

# 2. 초대 파일을 다른 사람에게 전달
# (이메일, 메신저 등)

# 3. 상대방이 파일로 접속
torrent-chat join --file invite_001.ryu
```

### 시나리오 3: 파일 공유 및 다운로드

```bash
# === 멤버 A (파일 제공자) ===

# 1. 파일 공유
torrent-chat share --file big_movie.mp4
# -> P2P 서버 시작 (포트 4000)

# 2. 계속 실행 유지 (파일 제공)
torrent-chat listen


# === 멤버 B (다운로더) ===

# 1. 공유 파일 목록 확인
torrent-chat list

# 2. 파일 다운로드
torrent-chat download --id <file_id> --output ~/Downloads

# 3. 다운로드 완료!
```

### 시나리오 4: 재접속

```bash
# 1. 이전에 저장된 세션 키로 재접속
torrent-chat rejoin --session <your_session_key>

# 또는 설정 파일에서 세션 키 확인
cat ~/.torrent-chat.json

# 2. 세션 키 복사 후 재접속
torrent-chat rejoin --session 539dc220ec11015e...
```

### 시나리오 5: 디렉토리 전체 공유

```bash
# 1. 여러 파일이 있는 디렉토리 공유
torrent-chat share --dir ~/photos

# 출력:
# Sharing files from directory: ~/photos
# ✓ Shared 25 files
```

## 설정

### 설정 파일

설정은 `~/.torrent-chat.json`에 자동 저장됩니다.

```json
{
  "server_url": "ws://127.0.0.1:3000/ws",
  "session_key": "539dc220ec11015e684578f2c125c496980ff28803328ccfeefa84f1f7dcf158"
}
```

**설정 항목:**
- `server_url`: WebSocket 서버 주소
- `session_key`: 자동 저장된 세션 키

### 포트 설정

| 용도 | 기본 포트 | 변경 방법 |
|------|----------|-----------|
| WebSocket 서버 | 3000 | `host --port <PORT>` |
| P2P 파일 서버 | 4000 | 코드 수정 필요 |

### 방화벽 설정

P2P 파일 공유를 위해 다음 포트를 허용해야 합니다:

```bash
# Linux (ufw)
sudo ufw allow 3000/tcp  # WebSocket
sudo ufw allow 4000/tcp  # P2P 파일 서버

# Windows Firewall
# 제어판 -> 방화벽 -> 고급 설정 -> 인바운드 규칙
# 포트 3000, 4000 TCP 허용
```

## 문제 해결

### 연결 실패

**증상:**
```
Error: Failed to connect to server
```

**해결:**
1. 서버가 실행 중인지 확인
   ```bash
   # 서버 로그 확인
   ./target/release/torrent-chat-server
   ```

2. 서버 주소가 올바른지 확인
   ```bash
   # 설정 파일 확인
   cat ~/.torrent-chat.json
   ```

3. 방화벽 확인
   ```bash
   # 포트 3000이 열려있는지 확인
   netstat -an | grep 3000
   ```

### 인증 실패

**증상:**
```
Error: Authentication failed: Invalid or expired token
```

**원인:**
- 초대 파일이 이미 사용됨 (1회용)
- 초대 파일이 만료됨
- 서버가 재시작되어 토큰이 무효화됨

**해결:**
```bash
# 새 초대 파일 생성
torrent-chat invite
```

### 파일 다운로드 실패

**증상:**
```
Error: No peers available for this file
```

**원인:**
- 파일을 공유한 멤버가 오프라인
- P2P 파일 서버가 실행 중이 아님

**해결:**
1. 파일 제공자가 온라인인지 확인
2. 파일 제공자가 P2P 서버를 실행 중인지 확인
   ```bash
   # 파일 공유 후 계속 실행 유지
   torrent-chat share --file myfile.zip
   torrent-chat listen  # 또는 다른 명령으로 연결 유지
   ```

### Heartbeat 타임아웃

**증상:**
```
WARN Heartbeat timeout for 127.0.0.1:56789, disconnecting
```

**원인:**
- 클라이언트가 5분 동안 Heartbeat를 전송하지 않음
- 네트워크 연결 끊김

**해결:**
- `listen` 명령으로 연결 유지 (자동 Heartbeat 전송)
- 또는 `rejoin`으로 재접속

### 최대 멤버 수 초과

**증상:**
```
Error: Maximum members reached
```

**원인:**
- 그룹에 이미 16명이 참여 중

**해결:**
- 기존 멤버 제거 (현재 구현에서는 서버 재시작)
- 또는 새 그룹 생성

## 고급 사용법

### 로그 레벨 조정

```bash
# 디버그 로그 활성화
RUST_LOG=debug torrent-chat listen

# 특정 모듈 로그
RUST_LOG=torrent_chat::client=debug torrent-chat listen
```

### 멀티 그룹 운영

```bash
# 그룹 1 (포트 3000)
./target/release/torrent-chat-server &

# 그룹 2 (포트 3001)
torrent-chat host --port 3001 &

# 그룹 1 접속
torrent-chat join --file group1_invite.ryu

# 그룹 2 접속
torrent-chat join --file group2_invite.ryu
```

### 스크립트 자동화

```bash
#!/bin/bash
# auto_share.sh - 디렉토리 감시 및 자동 공유

watch_dir="$1"

while true; do
    for file in "$watch_dir"/*; do
        if [[ -f "$file" ]]; then
            torrent-chat share --file "$file"
        fi
    done
    sleep 60
done
```

## 참고 자료

- [서버 아키텍처](./ARCHITECTURE.md) (예정)
- [프로토콜 명세](./PROTOCOL.md) (예정)
- [개발 가이드](./DEVELOPMENT.md) (예정)

## 라이센스

이 프로젝트는 MIT 라이센스 하에 배포됩니다.
