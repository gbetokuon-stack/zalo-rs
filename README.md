# Zalo-RS

Ứng dụng Zalo Desktop viết bằng **Rust**, nhẹ và mượt theo phong cách **Discord Dark**, chạy native trên **Linux** (GTK4 + WebKitGTK 6.0) và **Windows** (tao + wry / WebView2).

## Điểm nổi bật

- **Siêu nhẹ & không nhúng Electron/Chromium**: Tận dụng WebView gốc của hệ điều hành (`WebKitGTK 6.0` trên Linux, `WebView2` trên Windows 10/11), giảm đáng kể RAM và dung lượng file thực thi.
- **Giao diện tối kiểu Discord (`Discord Dark` & `AMOLED Midnight`)**:
  - **Discord Dark** (mặc định): Nền chat `#313338`, sidebar `#2b2d31`, thanh điều hướng `#1e1f22`, điểm nhấn `#5865f2`.
  - **AMOLED Midnight**: Nền tối sâu `#0e1014` tối ưu cho màn hình OLED.
  - **Zalo Original**: Giao diện gốc của Zalo Web.
  - Hỗ trợ **Compact Layout**, thanh cuộn gọn, giữ nguyên độ tương phản cho màn hình đăng nhập QR, và tùy biến thêm qua `custom.css`.
- **Không nháy trắng khi khởi động**: Đặt màu nền WebView khớp với theme đang chọn ngay từ lúc tạo cửa sổ trên cả Linux và Windows.
- **Tích hợp Native OS**:
  - **System Tray** (`ksni` StatusNotifierItem trên Linux, `tray-icon` trên Windows) với dấu chấm đỏ khi có tin nhắn chưa đọc.
  - **Close to Tray**: Bấm nút đóng (`X`) sẽ thu nhỏ xuống khay hệ thống thay vì thoát hẳn (có thể bật/tắt).
  - **Desktop Notifications**: Chuyển tiếp thông báo tin nhắn mới ra thông báo gốc của hệ điều hành.
  - **Single Instance**: Mở lại `zalo-rs` khi app đang chạy sẽ tự động focus cửa sổ hiện tại.
  - **External Links**: Link ngoài Zalo tự động mở bằng trình duyệt mặc định; link đăng nhập/chat (`zalo.me`, `zaloapp.com`, `zdn.vn`) giữ nguyên trong app.
- **Lưu phiên đăng nhập**: Cookie, IndexedDB và dữ liệu web được lưu bền vững theo user profile.

## Phím tắt trong app

| Phím tắt | Chức năng |
| --- | --- |
| `Ctrl + ,` | Mở/đóng bảng **Zalo-RS Settings** (chọn Theme, Compact Layout, Close to Tray, Notifications) |
| `Ctrl + Shift + T` | Chuyển nhanh giữa `Discord Dark` → `AMOLED Midnight` → `Zalo Original` |
| `Ctrl + R` / `F5` | Tải lại Zalo Web |
| `Ctrl + Q` | Thoát hẳn ứng dụng |

Hoặc bấm nút bánh răng `⚙` ở góc dưới bên trái cửa sổ.

## Cấu hình & dữ liệu

File cấu hình (`config.toml`) nằm tại:
- **Linux**: `~/.config/zalo-rs/config.toml`
- **Windows**: `%APPDATA%\zalo-rs\config.toml`

Các tùy chọn trong `config.toml`:
- `theme`: `"discord-dark"` | `"amoled-midnight"` | `"zalo-default"`
- `compact_mode`: `true` / `false`
- `close_to_tray`: `true` / `false`
- `start_minimized`: `true` / `false`
- `notifications`: `true` / `false`
- `window_width`, `window_height`: kích thước cửa sổ mặc định (`1220` × `820`)
- `custom_css_path`: đường dẫn tới file CSS tùy chỉnh (mặc định đọc `custom.css` cùng thư mục cấu hình)

Thư mục dữ liệu phiên đăng nhập:
- **Linux**: `~/.local/share/zalo-rs/webkit-data`
- **Windows**: `%LOCALAPPDATA%\zalo-rs\webview2-profile`

## Build từ mã nguồn

### Linux (GTK4 + WebKitGTK 6.0)

Cài Rust toolchain (`rustup`) và các thư viện hệ thống (Ubuntu 24.04+ / 26.04 / Debian):

```bash
sudo apt-get update
sudo apt-get install -y libgtk-4-dev libwebkitgtk-6.0-dev libsoup-3.0-dev pkg-config
```

Kiểm tra test, build bản release và chạy:

```bash
cargo test
cargo build --release
./target/release/zalo-rs
```

(Tùy chọn) Cài đặt vào hệ thống kèm desktop entry & icon:

```bash
install -Dm755 target/release/zalo-rs ~/.local/bin/zalo-rs
install -Dm644 assets/zalo-rs.desktop ~/.local/share/applications/zalo-rs.desktop
install -Dm644 assets/zalo-rs.svg ~/.local/share/icons/hicolor/scalable/apps/zalo-rs.svg
```

### Windows (10 / 11 — WebView2)

Yêu cầu Rust (`rustup` MSVC toolchain) và Microsoft Edge WebView2 Runtime (thường đã cài sẵn trên Windows 10/11):

```powershell
cargo test
cargo build --release
.\target\release\zalo-rs.exe
```

Hoặc dùng workflow GitHub Actions tại [`.github/workflows/build.yml`](.github/workflows/build.yml) để tự động kiểm tra test và đóng gói bản phát hành cho cả Linux và Windows.

## Khắc phục sự cố (WebKitGTK & lỗi trắng màn hình)

Phiên bản hiện tại đã xử lý triệt để các nguyên nhân gây trắng màn hình trên Linux WebKitGTK 6.0:

1. **Tự động tắt DMA-BUF renderer trên Linux**: `zalo-rs` mặc định đặt `WEBKIT_DISABLE_DMABUF_RENDERER=1` ngay trước khi khởi tạo GTK/WebKit để tránh lỗi render bề mặt trắng trơn trên Wayland, Mesa hoặc NVIDIA. Nếu máy bạn hỗ trợ tốt và muốn thử bật lại, hãy chạy với `WEBKIT_DISABLE_DMABUF_RENDERER=0 ./target/release/zalo-rs`.
2. **Tránh treo cache trên WebKitGTK 2.52+**: `NetworkSession` dùng persistent `webkit-data` (giữ nguyên cookie/đăng nhập) nhưng tắt thư mục `webkit-cache` rời (đồng thời tự dọn cache cũ), khắc phục tình trạng `chat.zalo.me` bị kẹt ở `LoadEvent::Committed` với `#app` ẩn (`display: none`).
3. **Trang báo lỗi & tự phục hồi khi renderer dừng**: Khi mất mạng hoặc WebKit web-process gặp sự cố, app hiển thị màn hình lỗi theo theme tối kèm nút **Retry** thay vì trắng màn hình im lặng.

### Chẩn đoán thêm khi gặp lỗi hiển thị

- Chạy kèm log debug của WebKit và vòng đời tải trang:

  ```bash
  ZALO_RS_DEBUG=1 ./target/release/zalo-rs
  ```

- Nếu vẫn gặp lỗi render GPU trên driver đồ họa cũ, thử thêm:

  ```bash
  WEBKIT_DISABLE_COMPOSITING_MODE=1 ./target/release/zalo-rs
  ```

- Nếu dữ liệu web cũ bị hỏng, đóng app hoàn toàn rồi xóa cache/profile (lưu ý: xóa `webkit-data` sẽ cần đăng nhập lại QR):

  ```bash
  rm -rf ~/.cache/zalo-rs ~/.local/share/zalo-rs/webkit-data
  ```
