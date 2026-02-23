# torrent-chat 유저 시나리오 문서

실제 유저가 CLI를 통해 경험하는 흐름을 중심으로 작성.

---

## 시나리오 1: 방장이 방을 만들고 멤버를 초대한다

```
[shell 1]
$ torrent-chat host

서버 시작 중...
로컬 IP 감지:    192.168.0.10
사설 IP 감지:    192.168.0.10
공인 IP 조회 중...
공인 IP 감지:    203.0.113.45
포트 자동 할당:  34521
서버 시작 완료.

초대 파일을 생성하려면: torrent-chat invite
```

```
[shell 1]
$ torrent-chat invite

초대 파일 생성 완료: invite_001.ryu
멤버에게 이 파일을 전달하세요.
※ 1회용입니다. 1명만 사용 가능합니다.
```

```
멤버에게 invite_001.ryu 파일을 외부 수단으로 전달
(카카오톡, 이메일, USB 등)
```

---

## 시나리오 2: 멤버가 방에 접속한다

```
[shell 1]
$ torrent-chat join --file invite_001.ryu

접속 중...
인증 성공.
닉네임 자동 할당: #Michael
현재 멤버: 2명

[shell 2]
$ torrent-chat listen

수신 대기 중...
#Notification #Michael 입장
```

---

## 시나리오 3: 채팅을 주고받는다

```
[방장 shell 1]
$ torrent-chat send "안녕하세요!"

[멤버 shell 2 출력]
#Host 안녕하세요!

[멤버 shell 1]
$ torrent-chat send "반갑습니다!"

[방장 shell 2 출력]
#Michael 반갑습니다!
```

---

## 시나리오 4: 파일을 공유한다

### 4-1. 파일 공유 등록

```
[방장 shell 1]
$ torrent-chat share --file ./data/movie.mp4

공유 등록 완료: movie.mp4 (4.2 GB)

[전체 멤버 shell 2 출력]
#Notification 새 파일 공유됨: movie.mp4 (4.2 GB)
```

### 4-2. 폴더 공유 등록

```
[멤버 shell 1]
$ torrent-chat share --dir ./documents

공유 등록 완료: documents/ (파일 12개, 총 800 MB)

[전체 멤버 shell 2 출력]
#Notification 새 폴더 공유됨: documents/ (12개, 800 MB)
```

---

## 시나리오 5: 공유된 파일 목록을 확인하고 다운로드한다

### 5-1. 목록 확인

```
[멤버 shell 1]
$ torrent-chat list

공유 파일 목록
─────────────────────────────────────
[1] movie.mp4       4.2 GB   피어: 1
[2] report.pdf      2.3 MB   피어: 3
[3] archive.zip     1.1 GB   피어: 2
─────────────────────────────────────
```

### 5-2. 파일 다운로드

```
[멤버 shell 1]
$ torrent-chat download --id 1

movie.mp4 다운로드 시작...
저장 경로: ./downloads/movie.mp4

[shell 2에서 수신 메시지 계속 출력 가능]
```

### 5-3. 폴더 전체 다운로드

```
[멤버 shell 1]
$ torrent-chat download --id 3 --all

archive.zip 다운로드 시작...
```

---

## 시나리오 6: 진척도를 확인한다

```
[멤버 shell 1]
$ torrent-chat status

현재 전송 현황
─────────────────────────────────────
파일명:     movie.mp4
진척도:     67%
전송 속도:  15 MB/s
남은 시간:  약 23초
피어 수:    4
─────────────────────────────────────
```

---

## 시나리오 7: 멤버가 잠시 나갔다가 돌아온다

```
[멤버가 연결 끊김]

[전체 멤버 shell 2 출력]
#Notification #Michael 연결 끊김

[멤버가 재접속 시도]
$ torrent-chat rejoin --session <세션키>

재접속 성공.
다운로드 재개: movie.mp4 67% → 계속 진행
```

---

## 시나리오 8: 방장이 추가 멤버를 초대한다

```
[방장 shell 1]
$ torrent-chat invite

초대 파일 생성 완료: invite_002.ryu
멤버에게 이 파일을 전달하세요.
※ 1회용입니다. 1명만 사용 가능합니다.

현재 멤버: 3 / 16
```

---

## 시나리오 9: 최대 인원 초과 시 초대 시도

```
[방장 shell 1]
$ torrent-chat invite

초대 파일 생성 실패.
현재 멤버: 16 / 16 (최대 인원 초과)
```

---

## 시나리오 10: 잘못된 초대 파일로 접속 시도

```
[멤버 shell 1]
$ torrent-chat join --file invite_001.ryu

접속 중...
인증 실패. (이미 사용된 초대 파일이거나 손상된 파일)
방장에게 새 초대 파일을 요청하세요.
```

---

## 시나리오 11: 공유 파일이 사라진다 (피어 퇴장)

```
[피어 1명이 유일하게 공유 중인 파일의 멤버 퇴장]

[전체 멤버 shell 2 출력]
#Notification movie.mp4 공유 종료 (피어 없음)
```

```
[피어 2명 이상이 공유 중인 파일의 멤버 퇴장]

[전체 멤버 shell 2 출력]
#Notification #James 퇴장
※ movie.mp4 공유 계속 유지 (피어: 2)
```

---

## 시나리오 12: 방장이 방을 종료한다

```
[방장 shell 1]
$ torrent-chat stop

서버 종료 중...
전체 멤버에게 종료 알림 전송.
서버 종료 완료.

[전체 멤버 shell 2 출력]
#Notification 서버가 종료되었습니다. 연결이 끊깁니다.
```

---

## 시나리오 13: 현재 멤버 목록을 확인한다

```
[방장 또는 멤버 shell 1]
$ torrent-chat members

현재 멤버 목록 (3 / 16)
─────────────────────────────────────
#Host      (방장)   연결 중
#Michael             연결 중
#James               연결 중
─────────────────────────────────────
```

---

## 시나리오 15: 방장 client가 비정상 종료된다 (heartbeat)

```
방장 client 크래시
→ 서버가 5분 주기 live 메시지 전송
→ 응답 없음 감지
→ 서버 자동 종료

[전체 멤버 shell 2 출력]
#Notification 서버 연결이 끊겼습니다. (방장 응답 없음)

※ 최대 5분 이내에 자동 종료됩니다.
※ 로컬에 저장 완료된 파일은 유지됩니다.
```

---

## 시나리오 16: 방장이 명시적으로 서버를 종료한다

```
[방장 shell 1]
$ torrent-chat stop

서버 종료 중...
전체 멤버에게 종료 알림 전송.
서버 종료 완료.

[전체 멤버 shell 2 출력]
#Notification 서버가 종료되었습니다. 연결이 끊깁니다.
```

```
[방장 서버 크래시]

[전체 멤버 shell 2 출력]
#Notification 서버 연결이 끊겼습니다.

※ 로컬에 저장 완료된 파일은 유지됩니다.
※ 진행 중이던 다운로드는 중단됩니다.
※ 재접속하려면 방장에게 새 방 개설을 요청하세요.
```
