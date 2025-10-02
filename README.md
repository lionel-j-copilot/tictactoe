# 🎮 틱택토 게임 (Rust + WebAssembly)

Rust와 WebAssembly로 만든 멋진 틱택토 게임입니다!

## ✨ 특징

- 🦀 100% Rust로 게임 로직 구현
- ⚡ WebAssembly로 컴파일되어 브라우저에서 빠르게 실행
- 🎨 현대적이고 아름다운 UI 디자인
- 📱 반응형 디자인 (모바일 지원)
- 🎭 부드러운 애니메이션 효과

## 🚀 빌드 및 실행 방법

### 사전 요구사항

1. Rust 설치:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. wasm-pack 설치:
```bash
cargo install wasm-pack
```

### 빌드

```bash
wasm-pack build --target web
```

### 빌드 정리

빌드 결과물을 정리하고 싶다면:

```bash
# pkg 폴더만 삭제
rm -rf pkg

# 완전한 정리 (target 폴더 포함)
cargo clean && rm -rf pkg
```

### 실행

간단한 HTTP 서버를 실행합니다:

```bash
# Python이 설치되어 있다면
python3 -m http.server 8080

# 또는 Node.js가 설치되어 있다면
npx http-server -p 8080
```

브라우저에서 `http://localhost:8080`을 열어주세요!

## � 배포 (GitHub Pages)

### 방법 1: 간단한 배포

1. `.gitignore`에서 `/pkg` 줄을 제거 또는 주석 처리:
```bash
# /pkg  ← 이렇게 주석 처리
```

2. 빌드하고 커밋:
```bash
wasm-pack build --target web
git add .
git commit -m "Add WASM build for deployment"
git push
```

3. GitHub 저장소 설정:
   - Settings → Pages
   - Source: Deploy from a branch
   - Branch: main (또는 master) → / (root) → Save

4. 배포 완료! `https://<username>.github.io/<repository>/`에서 확인

### 방법 2: docs 폴더 사용 (권장)

빌드 결과물을 별도 폴더로 관리:

```bash
# docs 폴더 생성 및 파일 복사
mkdir -p docs
cp index.html docs/
cp -r pkg docs/

# 커밋 및 푸시
git add docs/
git commit -m "Deploy to GitHub Pages"
git push
```

GitHub Pages 설정에서 Branch의 폴더를 `/docs`로 선택하세요.

### 방법 3: GitHub Actions 자동 배포 (고급)

`.github/workflows/deploy.yml` 파일을 생성하여 자동 빌드 및 배포를 설정할 수 있습니다.

## �🎯 게임 방법

1. 플레이어 X가 먼저 시작합니다
2. 빈 칸을 클릭하여 말을 놓습니다
3. 가로, 세로, 대각선으로 3개를 먼저 놓는 플레이어가 승리합니다
4. "새 게임" 버튼을 눌러 다시 시작할 수 있습니다

## 🛠️ 기술 스택

- **Rust**: 게임 로직
- **WebAssembly (wasm-bindgen)**: Rust와 JavaScript 연결
- **web-sys**: DOM 조작
- **HTML5/CSS3**: UI 디자인

## 📝 라이센스

MIT License

즐거운 게임 되세요! 🎉
