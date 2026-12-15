#!/usr/bin/env bash
set -euo pipefail

ROLE="${1:-controller}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BIN_DIR="$ROOT_DIR/os/dist/arm64"
OUT_DIR="$ROOT_DIR/os/dist/images"
WORK_DIR="$(mktemp -d)"

cleanup() {
  if [[ -n "${LOOP_DEV:-}" ]]; then
    umount "$WORK_DIR/mnt/boot/firmware" >/dev/null 2>&1 || true
    umount "$WORK_DIR/mnt" >/dev/null 2>&1 || true
    losetup -d "$LOOP_DEV" >/dev/null 2>&1 || true
  fi
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

case "$ROLE" in
  controller)
    IMG_NAME="bitxu-os-controller-arm64.img"
    SYSTEMD_DIR="$ROOT_DIR/os/bitxu-os-controller/systemd"
    UNITS=("bitxu-firstboot.service" "bitxu-paird.service" "bitxu-ctl.service")
    K3S_ROLE="server"
    ;;
  node)
    IMG_NAME="bitxu-os-node-arm64.img"
    SYSTEMD_DIR="$ROOT_DIR/os/bitxu-os-node/systemd"
    UNITS=("bitxu-firstboot.service" "bitxu-paird-node.service")
    K3S_ROLE="agent"
    ;;
  *)
    echo "Ús: $0 <controller|node>" >&2
    exit 1
    ;;
esac

if [[ ! -x "$BIN_DIR/bitxu-paird" ]] || [[ "$ROLE" == "controller" && ! -x "$BIN_DIR/bitxu-ctl" ]]; then
  echo "Falten binaris ARM64 a $BIN_DIR. Executa primer ./os/scripts/build-images.sh --cross-compile" >&2
  exit 1
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "mkimage.sh ha d'executar-se dins Linux (usa ./os/scripts/build-images.sh --build-img amb Docker)." >&2
  exit 1
fi

mkdir -p "$OUT_DIR" "$WORK_DIR/rootfs" "$WORK_DIR/mnt"
RAW_IMG="$WORK_DIR/$IMG_NAME"
truncate -s 2048M "$RAW_IMG"

parted -s "$RAW_IMG" mklabel msdos
parted -s "$RAW_IMG" mkpart primary fat32 4MiB 260MiB
parted -s "$RAW_IMG" set 1 boot on
parted -s "$RAW_IMG" mkpart primary ext4 260MiB 100%

LOOP_DEV="$(losetup --show -fP "$RAW_IMG")"
mkfs.vfat -F 32 -n BITXUBOOT "${LOOP_DEV}p1"
mkfs.ext4 -F -L BITXUROOT "${LOOP_DEV}p2"

mount "${LOOP_DEV}p2" "$WORK_DIR/mnt"
mkdir -p "$WORK_DIR/mnt/boot/firmware"
mount "${LOOP_DEV}p1" "$WORK_DIR/mnt/boot/firmware"

debootstrap --arch=arm64 --include=systemd,systemd-sysv,bluez,network-manager,avahi-daemon,curl,ca-certificates,open-iscsi,nfs-common bookworm "$WORK_DIR/mnt" http://deb.debian.org/debian

echo "bitxu-$ROLE" > "$WORK_DIR/mnt/etc/hostname"
mkdir -p "$WORK_DIR/mnt/usr/local/bin" "$WORK_DIR/mnt/var/lib/bitxu/certs" "$WORK_DIR/mnt/var/lib/bitxu/state/onboarding" "$WORK_DIR/mnt/var/lib/bitxu/backups" "$WORK_DIR/mnt/etc/systemd/system/multi-user.target.wants" "$WORK_DIR/mnt/etc/bitxu"
cp "$BIN_DIR/bitxu-paird" "$WORK_DIR/mnt/usr/local/bin/bitxu-paird"
chmod +x "$WORK_DIR/mnt/usr/local/bin/bitxu-paird"

if [[ "$ROLE" == "controller" ]]; then
  cp "$BIN_DIR/bitxu-ctl" "$WORK_DIR/mnt/usr/local/bin/bitxu-ctl"
  chmod +x "$WORK_DIR/mnt/usr/local/bin/bitxu-ctl"
  cp "$ROOT_DIR/os/k8s/longhorn-storage.yaml" "$WORK_DIR/mnt/etc/bitxu/longhorn-storage.yaml"
  cp "$ROOT_DIR/os/k8s/core-postgres.yaml" "$WORK_DIR/mnt/etc/bitxu/core-postgres.yaml"
  cp "$ROOT_DIR/os/k8s/backup-longhorn.yaml" "$WORK_DIR/mnt/etc/bitxu/backup-longhorn.yaml"
  cp "$ROOT_DIR/os/k8s/observability-logging.yaml" "$WORK_DIR/mnt/etc/bitxu/observability-logging.yaml"
fi

for unit in "${UNITS[@]}"; do
  cp "$SYSTEMD_DIR/$unit" "$WORK_DIR/mnt/etc/systemd/system/$unit"
  ln -sf "/etc/systemd/system/$unit" "$WORK_DIR/mnt/etc/systemd/system/multi-user.target.wants/$unit"
done

cat > "$WORK_DIR/mnt/usr/local/bin/bitxu-firstboot.sh" <<EOF
#!/usr/bin/env bash
set -euo pipefail
if ! command -v k3s >/dev/null 2>&1; then
  if [[ "$K3S_ROLE" == "server" ]]; then
    curl -sfL https://get.k3s.io | INSTALL_K3S_EXEC="server --write-kubeconfig-mode=644" sh -
    kubectl apply -f /etc/bitxu/longhorn-storage.yaml || true
    kubectl apply -f /etc/bitxu/core-postgres.yaml || true
    kubectl apply -f /etc/bitxu/backup-longhorn.yaml || true
    kubectl apply -f /etc/bitxu/observability-logging.yaml || true
  fi
fi
touch /etc/bitxu/.firstboot-done
EOF
chmod +x "$WORK_DIR/mnt/usr/local/bin/bitxu-firstboot.sh"

sync
umount "$WORK_DIR/mnt/boot/firmware"
umount "$WORK_DIR/mnt"
losetup -d "$LOOP_DEV"
LOOP_DEV=""

xz -T0 -6 -c "$RAW_IMG" > "$OUT_DIR/${IMG_NAME}.xz"
(cd "$OUT_DIR" && sha256sum "${IMG_NAME}.xz" > "${IMG_NAME}.xz.sha256")
echo "✅ Imatge generada: $OUT_DIR/${IMG_NAME}.xz"
