#!/bin/bash
# A make-believe Active Directory (Samba) to try Orbit's logins against, on a
# bare Debian 13 of its own (an unprivileged container will do).
#   domain.sh ADDRESS ALLOWED      ALLOWED: who may reach it, as nftables says it
# Beside it, NAME.password for administrator, ana, bruno and gil. ana and
# bruno are in Orbit-Users, gil in Orbit-Users and Orbit-Admins; carla in
# neither: she must be refused.
set -euo pipefail
address=$1 allowed=$2; here=$(cd "$(dirname "$0")" && pwd); export DEBIAN_FRONTEND=noninteractive LC_ALL=C.UTF-8
realm=AD.ORBIT.TEST; forward=$(awk '/^nameserver/{print $2; exit}' /etc/resolv.conf)
apt-get update -qq; apt-get install -y -qq --no-install-recommends samba samba-ad-dc samba-ad-provision samba-dsdb-modules samba-vfs-modules winbind krb5-user ldb-tools nftables ldap-utils dnsutils >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; exit 1; }
cat > /etc/nftables.conf <<N
flush ruleset
table inet ad { chain input { type filter hook input priority filter; policy drop;
  ct state established,related accept; iif lo accept; icmp type echo-request accept; ip saddr $allowed accept; }
}
N
systemctl enable -q --now nftables; nft -f /etc/nftables.conf
systemctl disable -q --now smbd nmbd winbind 2>/dev/null || true; systemctl mask -q smbd nmbd winbind
if [ ! -e /var/lib/samba/private/krb5.conf ]; then
  # Begun and not finished: from nothing.
  rm -rf /etc/samba/smb.conf /var/lib/samba/private/* /var/lib/samba/sysvol/* /var/lib/samba/xattr.tdb /var/cache/samba/* /run/samba/*
  # Its own accounts' numbers, within what an unprivileged container has.
  sed -i 's/^lowerBound: 3000000/lowerBound: 30000/; s/^upperBound: 4000000/upperBound: 40000/' /usr/share/samba/setup/idmap_init.ldif
  # Its files' ACLs in a database: security.* attributes are the host's here.
  samba-tool domain provision --realm=$realm --domain=ORBITLAB --server-role=dc --dns-backend=SAMBA_INTERNAL --host-ip="$address" \
    --adminpass="$(cat "$here/administrator.password")" --option="vfs objects = dfs_samba4 acl_xattr xattr_tdb" --option="dns forwarder = $forward" >/tmp/provision.log 2>&1 || { tail -15 /tmp/provision.log; exit 1; }
fi
cp /var/lib/samba/private/krb5.conf /etc/krb5.conf
# Its certificate, by an authority of the lab's own, naming the server as
# clients check it (Samba's own names it the old way): /etc/samba/tls/ca.pem
# is what they are to believe.
T=/etc/samba/tls; host=$(hostname).ad.orbit.test
if [ ! -s $T/cert.pem ]; then
  mkdir -p -m 700 $T; p="-newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes"
  openssl req -x509 $p -days 825 -subj "/CN=Orbit lab directory authority" -keyout $T/ca.key -out $T/ca.pem -addext keyUsage=critical,keyCertSign,cRLSign 2>/dev/null
  openssl req $p -subj "/CN=$host" -keyout $T/key.pem -out $T/csr 2>/dev/null
  openssl x509 -req -in $T/csr -CA $T/ca.pem -CAkey $T/ca.key -days 825 -out $T/cert.pem -extfile <(printf 'subjectAltName=DNS:%s,DNS:ad.orbit.test\nextendedKeyUsage=serverAuth\n' "$host") 2>/dev/null
  chmod 600 $T/*.key $T/key.pem; rm $T/csr
fi
grep -q 'tls certfile' /etc/samba/smb.conf || sed -i "/^\[global\]/a\\tls enabled = yes\ntls cafile = $T/ca.pem\ntls certfile = $T/cert.pem\ntls keyfile = $T/key.pem" /etc/samba/smb.conf
systemctl unmask -q samba-ad-dc; systemctl enable -q samba-ad-dc; systemctl restart samba-ad-dc; sleep 4
printf 'search ad.orbit.test\nnameserver 127.0.0.1\n' > /etc/resolv.conf
for g in Orbit-Users Orbit-Admins; do samba-tool group show $g >/dev/null 2>&1 || samba-tool group add $g; done
while read -r user first last groups; do
  file=$here/$user.password; [ -s "$file" ] || file=$here/ana.password
  samba-tool user show "$user" >/dev/null 2>&1 || samba-tool user add "$user" "$(cat "$file")" --given-name="$first" --surname="$last" --mail-address="$user@ad.orbit.test"
  for g in $groups; do samba-tool group addmembers "$g" "$user" >/dev/null; done
done <<U
ana Ana Souza Orbit-Users
bruno Bruno Lima Orbit-Users
gil Gil Rocha Orbit-Users Orbit-Admins
carla Carla Dias
U
echo "--- checks"
systemctl is-active samba-ad-dc; host -t SRV _ldap._tcp.ad.orbit.test 127.0.0.1 | tail -1; host -t A "$(hostname).ad.orbit.test" 127.0.0.1 | tail -1
kinit ana@$realm < "$here/ana.password" >/dev/null && klist | sed -n 2p; kdestroy
echo wrong | kinit ana@$realm >/dev/null 2>&1 && echo "WRONG PASSWORD TAKEN" || echo "a wrong password is refused"
samba-tool group listmembers Orbit-Users | sort | tr '\n' ' '; echo
