from playwright.sync_api import sync_playwright

def verify_frontend():
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        page = browser.new_page()
        try:
            # Wait for Vite dev server
            page.goto("http://localhost:1420")
            page.wait_for_load_state("networkidle")

            # Check for title
            print("Title:", page.title())

            # Check Sidebar color (approximate check by taking screenshot)
            page.screenshot(path="verification/frontend_state.png")
            print("Screenshot saved.")

            # Check Drag region exists
            drag_region = page.locator('[data-tauri-drag-region]')
            print("Drag regions found:", drag_region.count())

        except Exception as e:
            print("Error:", e)
        finally:
            browser.close()

if __name__ == "__main__":
    verify_frontend()
