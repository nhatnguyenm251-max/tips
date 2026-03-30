# Tips

## Title
**Tips: Ung ho creator bang token tren Stellar**

## Description
Tips la smart contract nho gon cho phep nguoi dung tip (ung ho) cho creator bang token tren Stellar. Contract tap trung vao mot luong giao dich don gian: nguoi dung xac thuc va chuyen token truc tiep toi dia chi creator duoc cau hinh truoc.

Muc dich cua du an:
- Tao mot use-case de hieu ve token transfer trong Soroban.
- Cung cap MVP cho nen tang creator economy.
- Chung minh cach xay contract ngan gon nhung huu dung trong thuc te.

Tai sao lam idea nay:
- Creator economy dang phat trien nhung thanh toan vi mo con bat cap.
- Stellar phi re, phu hop cho cac khoan tip nho.
- Co the trien khai nhanh va de mo rong voi frontend don gian.

## Tinh nang
- Khoi tao contract va luu dia chi creator/admin (`init`).
- Gui tip bang token bat ky tren Stellar (`tip`).
- Yeu cau nguoi gui ky xac thuc truoc khi chuyen token (`require_auth`).
- Su dung cross-contract token transfer de di chuyen tai san.
- Phat event `tip` de theo doi lich su ung ho.

## Contract
- Contract ID: `CBET24AUZ3S6Q3LMFLSJEH644LAGG3FP3TYGHQ3IW36VDJHJ4TR4BQJC`
- Explorer Link: https://stellar.expert/explorer/testnet/contract/CBET24AUZ3S6Q3LMFLSJEH644LAGG3FP3TYGHQ3IW36VDJHJ4TR4BQJC?filter=history

Anh chup man hinh contract:
<img width="1919" height="1025" alt="image" src="https://github.com/user-attachments/assets/5902ae7d-630f-4da3-82dd-c382b3d654ca" />

## Future scopes
- Ho tro message kem tip (thank-you note).
- Ho tro leaderboard top supporters theo tuan/thang.
- Tich hop NFT badge cho nguoi ung ho lau dai.
- Tao trang profile creator + lich su tip theo vi.

## Profile
- name: nhat nguyen
