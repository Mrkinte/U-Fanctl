#!/usr/bin/env bash
#
# 生成 fnOS fpk 与 tar.gz 发布包，版本号由调用方传入
#
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

ARCH=""
VERSION=""
PAYLOAD=""
OUT_DIR="$ROOT_DIR/dist"
KEY=""
CERT=""

die() {
    printf '错误: %s\n' "$*" >&2
    exit 1
}

usage() {
    printf '%s\n' \
        '用法: bash script/package-linux.sh --arch x64 --version <X.Y.Z> [选项]' \
        '' \
        '选项:' \
        '  --arch x64         目标架构，仅支持 x64' \
        '  --version VERSION  包版本，纯 X.Y.Z' \
        '  --payload DIR      发布产物目录，默认 bin/linux-x64' \
        '  --out DIR          输出目录，默认 dist' \
        '  --key FILE         签名私钥，需与 --cert 同时提供' \
        '  --cert FILE        签名证书，需与 --key 同时提供' \
        '' \
        '未指定 --key/--cert 时使用 fnpack 已导入的证书'
}

while [ $# -gt 0 ]; do
    case "$1" in
        --arch)
            [ $# -ge 2 ] || die "选项 $1 需要指定架构"
            ARCH="$2"
            shift
            ;;
        --version)
            [ $# -ge 2 ] || die "选项 $1 需要指定版本"
            VERSION="$2"
            shift
            ;;
        --payload)
            [ $# -ge 2 ] || die "选项 $1 需要指定目录"
            PAYLOAD="$2"
            shift
            ;;
        --out)
            [ $# -ge 2 ] || die "选项 $1 需要指定目录"
            OUT_DIR="$2"
            shift
            ;;
        --key)
            [ $# -ge 2 ] || die "选项 $1 需要指定文件"
            KEY="$2"
            shift
            ;;
        --cert)
            [ $# -ge 2 ] || die "选项 $1 需要指定文件"
            CERT="$2"
            shift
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

[ "$ARCH" = "x64" ] || die "--arch 仅支持 x64"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "版本必须形如 X.Y.Z，当前为 ${VERSION}"

if [ -n "$KEY" ] || [ -n "$CERT" ]; then
    [ -n "$KEY" ] && [ -n "$CERT" ] || die "--key 与 --cert 必须同时指定"
    [ -f "$KEY" ] || die "私钥不存在: $KEY"
    [ -f "$CERT" ] || die "证书不存在: $CERT"
    KEY="$(cd "$(dirname "$KEY")" && pwd)/$(basename "$KEY")"
    CERT="$(cd "$(dirname "$CERT")" && pwd)/$(basename "$CERT")"
fi

PAYLOAD="${PAYLOAD:-$ROOT_DIR/bin/linux-x64}"
[ -d "$PAYLOAD" ] || die "发布目录不存在: $PAYLOAD"
[ -f "$PAYLOAD/u-fanctl" ] || die "发布目录缺少可执行文件 u-fanctl: $PAYLOAD"
[ -f "$PAYLOAD/wwwroot/index.html" ] || die "发布目录缺少 wwwroot/index.html，请先构建前端"
chmod 755 "$PAYLOAD/u-fanctl"

[ -f "$ROOT_DIR/fnos-package/manifest.in" ] || die "缺少 fnos-package/manifest.in"
command -v fnpack >/dev/null 2>&1 || die "未找到 fnpack"

BUILD_DIR="$ROOT_DIR/.build/x64"
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR/fpk" "$OUT_DIR"

rsync -a --exclude 'app/server' "$ROOT_DIR/fnos-package/" "$BUILD_DIR/fpk/"
mkdir -p "$BUILD_DIR/fpk/app/server"
rsync -a "$PAYLOAD/" "$BUILD_DIR/fpk/app/server/"

sed -e "s/@VERSION@/$VERSION/" -e "s/@ARCH@/x86_64/" \
    "$ROOT_DIR/fnos-package/manifest.in" > "$BUILD_DIR/fpk/manifest"
rm -f "$BUILD_DIR/fpk/manifest.in"

if [ -n "$KEY" ]; then
    (cd "$BUILD_DIR/fpk" && fnpack build --key "$KEY" --cert "$CERT")
else
    (cd "$BUILD_DIR/fpk" && fnpack build)
fi

mv "$BUILD_DIR/fpk"/*.fpk "$OUT_DIR/u-fanctl-${VERSION}-fnos-x64.fpk"
tar -C "$PAYLOAD" -czf "$OUT_DIR/u-fanctl-${VERSION}-linux-x64.tar.gz" .

printf '完成: x64\n'
ls -1 "$OUT_DIR"
