#!/usr/bin/env bash
#
# 本地构建与发版入口：编译前端静态资源与 Rust 后端，或创建并推送发版标签
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT_DIR"

TARGET="${UFANCTL_TARGET:-x86_64-unknown-linux-musl}"
OUT_DIR="$ROOT_DIR/bin/linux-x64"
INITIAL_VERSION="2.0.0"
SKIP_WEBUI=0
MODE="dev"
MODE_SET=0
PREVIEW_ONLY=0
ASSUME_YES=0

die() {
    printf '错误: %s\n' "$*" >&2
    exit 1
}

usage() {
    printf '%s\n' \
        '用法: bash script/build.sh [选项]' \
        '' \
        '模式:' \
        '  --dev                构建开发版（默认）。标签提交上为 X.Y.Z，标签之后为 X.Y.Z-dev' \
        '  --release            正式发版。按约定式提交计算下一个版本，确认后创建并推送标签' \
        '  --preview            只预览版本号，不执行构建或打标签' \
        '' \
        '选项:' \
        '  --target <三元组>    Rust 目标，默认 x86_64-unknown-linux-musl' \
        '  --out <目录>         输出目录，默认 bin/linux-x64' \
        '  --skip-webui         跳过前端构建' \
        '  -y, --yes            跳过所有交互确认' \
        '  -h, --help           显示本帮助' \
        '' \
        '版本约定:' \
        '  - 唯一来源是 git tag（vX.Y.Z），与 build.rs 的解析规则一致' \
        '  - 没有 v* 标签时视为首次发版，固定为 v2.0.0' \
        '  - 正式发版要求 main 分支、工作区干净且与 origin/main 一致' \
        '  - 提交信息遵循约定式提交：' \
        '    BREAKING CHANGE 或 feat!: -> major，feat -> minor，其余 -> patch' \
        '' \
        '示例:' \
        '  bash script/build.sh                      # 开发版：构建前端与后端' \
        '  bash script/build.sh --preview            # 只看当前开发版版本号' \
        '  bash script/build.sh --release --preview  # 预览下一个正式版本号' \
        '  bash script/build.sh --release            # 创建并推送标签，由 Actions 编译发版' \
        '' \
        '未安装 musl 目标时先执行: rustup target add x86_64-unknown-linux-musl'
}

ask_yes() {
    local prompt="$1" answer

    if [ "$ASSUME_YES" = 1 ]; then
        return 0
    fi

    if ! read -r -p "$prompt [Y/n]: " answer; then
        printf '\n错误: 无法读取确认输入，请使用交互式终端运行或加 -y\n' >&2
        exit 1
    fi

    answer="${answer:-y}"

    case "$answer" in
        [yY] | [yY][eE][sS]) return 0 ;;
        *) return 1 ;;
    esac
}

require_git() {
    command -v git >/dev/null 2>&1 || die "未找到 git"
    git rev-parse --git-dir >/dev/null 2>&1 || die "当前目录不是 git 仓库"
}

last_tag() {
    git describe --tags --match 'v*' --abbrev=0 2>/dev/null || true
}

cargo_version() {
    sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1
}

dev_version() {
    local tag

    if ! git rev-parse --git-dir >/dev/null 2>&1; then
        cargo_version
        return 0
    fi

    if tag="$(git describe --tags --exact-match --match 'v*' HEAD 2>/dev/null)"; then
        printf '%s\n' "${tag#v}"
        return 0
    fi

    tag="$(last_tag)"

    if [ -n "$tag" ]; then
        printf '%s\n' "${tag#v}-dev"
    else
        cargo_version
    fi
}

check_release_env() {
    local branch changes local_head remote_head

    require_git
    branch="$(git branch --show-current)"
    [ "$branch" = "main" ] || die "只能在 main 分支发版，当前为 ${branch:-detached}"

    changes="$(git status --porcelain --untracked-files=no)"
    [ -z "$changes" ] || die "工作区有未提交改动，请先提交或暂存"

    git fetch --tags --quiet || die "拉取远端标签失败"

    local_head="$(git rev-parse HEAD)"
    remote_head="$(git rev-parse origin/main 2>/dev/null || true)"
    [ -n "$remote_head" ] || die "未找到 origin/main，请先推送 main"
    [ "$local_head" = "$remote_head" ] || die "本地 main 与 origin/main 不一致，请先同步"
}

compute_release_version() {
    local tag range base major minor patch subjects subject_log

    tag="$(last_tag)"

    if [ -z "$tag" ]; then
        NEXT_VERSION="$INITIAL_VERSION"
        BASE_TAG=""
        BUMP="initial"
        RANGE="HEAD"
        return 0
    fi

    range="${tag}..HEAD"
    [ -n "$(git log --format=%s "$range")" ] || die "自 ${tag} 以来没有新提交，无需发版"

    base="${tag#v}"
    base="${base%%-*}"
    IFS=. read -r major minor patch <<<"$base"
    major="${major:-0}"
    minor="${minor:-0}"
    patch="${patch:-0}"

    subjects="$(git log --format=%s "$range")"
    subject_log="$(git log --format='%s%n%b' "$range")"

    if grep -qE 'BREAKING CHANGE|^[[:alnum:]_()-]+!:' <<<"$subject_log"; then
        BUMP="major"
        major=$((major + 1))
        minor=0
        patch=0
    elif grep -qE '^feat' <<<"$subjects"; then
        BUMP="minor"
        minor=$((minor + 1))
        patch=0
    else
        BUMP="patch"
        patch=$((patch + 1))
    fi

    NEXT_VERSION="${major}.${minor}.${patch}"
    BASE_TAG="$tag"
    RANGE="$range"
}

while [ $# -gt 0 ]; do
    case "$1" in
        --dev)
            if [ "$MODE_SET" = 1 ] && [ "$MODE" != "dev" ]; then
                die "--dev 与 --release 不能同时使用"
            fi
            MODE="dev"
            MODE_SET=1
            ;;
        --release)
            if [ "$MODE_SET" = 1 ] && [ "$MODE" != "release" ]; then
                die "--dev 与 --release 不能同时使用"
            fi
            MODE="release"
            MODE_SET=1
            ;;
        --preview | --dry-run)
            PREVIEW_ONLY=1
            ;;
        --target)
            [ $# -ge 2 ] || die "选项 $1 需要指定目标"
            TARGET="$2"
            shift
            ;;
        --out)
            [ $# -ge 2 ] || die "选项 $1 需要指定目录"
            OUT_DIR="$2"
            shift
            ;;
        --skip-webui)
            SKIP_WEBUI=1
            ;;
        -y | --yes)
            ASSUME_YES=1
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            die "未知参数: $1（使用 --help 查看用法）"
            ;;
    esac
    shift
done

if [ "$MODE" = "release" ]; then
    check_release_env
    compute_release_version

    VERSION="$NEXT_VERSION"

    if [ -n "$BASE_TAG" ]; then
        printf '发布模式：正式版\n上一版本：%s\n提交范围：%s（%s 个提交）\n变更类型：%s\n新版本：  v%s\n' \
            "$BASE_TAG" "$RANGE" "$(git rev-list --count "$RANGE")" "$BUMP" "$VERSION"
    else
        printf '发布模式：首次发版\n提交：%s\n新版本：  v%s\n' \
            "$(git rev-parse --short HEAD)" "$VERSION"
    fi

    if [ "$PREVIEW_ONLY" = 1 ]; then
        printf '预览模式，未创建标签\n'
        exit 0
    fi

    ask_yes "确认创建并推送标签 v${VERSION}?" || die "已取消发版"

    git rev-parse -q --verify "refs/tags/v${VERSION}" >/dev/null && die "标签 v${VERSION} 已存在"

    git tag -a "v${VERSION}" -m "v${VERSION}" || die "创建标签失败"
    git push origin "v${VERSION}" || die "推送标签 v${VERSION} 失败"

    printf '标签 v%s 已推送，编译、打包与发布将由 GitHub Actions 执行\n' "$VERSION"
    exit 0
fi

VERSION="$(dev_version)"
[ -n "$VERSION" ] || die "无法解析版本号"

printf '构建模式：开发版\n构建版本：%s\n目标：%s\n' "$VERSION" "$TARGET"

if [ "$PREVIEW_ONLY" = 1 ]; then
    printf '预览模式，未执行构建\n'
    exit 0
fi

ask_yes "确认使用版本 ${VERSION} 继续构建?" || die "已取消构建"

if [ "$SKIP_WEBUI" = 0 ]; then
    [ -f "$ROOT_DIR/webui/package.json" ] || die "缺少 webui/package.json"
    [ -d "$ROOT_DIR/webui/node_modules" ] || die "请先运行 (cd webui && npm ci) 安装依赖"
    (cd "$ROOT_DIR/webui" && npm run build)
else
    printf '跳过前端构建，使用已有 wwwroot\n'
fi

[ -f "$ROOT_DIR/wwwroot/index.html" ] || die "缺少 wwwroot/index.html"

cargo build --release --target "$TARGET"

mkdir -p "$OUT_DIR"
rm -rf "$OUT_DIR/wwwroot"
install -m 755 "$ROOT_DIR/target/$TARGET/release/u-fanctl" "$OUT_DIR/u-fanctl"
cp -a "$ROOT_DIR/wwwroot" "$OUT_DIR/wwwroot"

printf '产物目录: %s\n' "$OUT_DIR"
