# PHẦN MỀM VẼ YẾU ĐỒ & SA BÀN SỐ TÁC CHIẾN PRO (v7.9.0)

Gói mã nguồn đóng gói tự động ra **phần mềm Windows (.exe)** bằng **Tauri v2 + GitHub Actions** (siêu nhẹ ~6–10 MB, chạy mượt trên máy tính văn phòng RAM 4GB không cần card đồ họa rời).

## Cấu trúc thư mục
- `.github/workflows/build-windows-exe.yml`: Quy trình GitHub Actions tự động biên dịch ra file `.exe`.
- `web/index.html`: Phần mềm Yếu Đồ & Sa Bàn Số 2D/3D (đã gắn Logo quân sự).
- `assets/logo.png`: Logo quân sự 512×512 nền trong suốt.
- `src-tauri/`: Cấu hình Tauri v2, mã khởi chạy Windows & bộ icon `.ico`.

## Cách lấy file .EXE bằng GitHub (không cần cài phần mềm biên dịch)
1. Tạo một Repository mới trên GitHub (nên chọn **Private**).
2. Push toàn bộ thư mục này lên nhánh `main`:
   ```bash
   git init
   git add .
   git commit -m "Dong goi EXE v7.9.0"
   git branch -M main
   git remote add origin https://github.com/<TEN_TAI_KHOAN>/<TEN_REPO>.git
   git push -u origin main
   ```
3. Vào tab **Actions** trên GitHub, chờ 3–5 phút để hoàn thành.
4. Sau khi hoàn thành (tick xanh), quay lại trang chủ repo → cột bên phải mục **Releases** → chọn **YeuDoSaBanSoPro v7.9.0** → tải 2 file:
   - `YeuDoSaBanSoPro_Setup_v7.9.0.exe`: Bộ cài đặt Windows (tự tạo biểu tượng Logo ngoài Desktop & Start Menu).
   - `YeuDoSaBanSoPro_Portable.exe`: Bản chạy ngay không cần cài đặt (chép USB chạy trực tiếp).
