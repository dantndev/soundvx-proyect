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

            # Check Sidebar items (Favorites)
            favorites = page.locator('text=Favorites')
            print("Favorites found:", favorites.count())

            # Check Window Controls presence
            window_controls = page.locator('button > svg.lucide-x')
            print("Close button found:", window_controls.count())

            # Screenshot
            page.screenshot(path="verification/ui_fixes.png")
            print("Screenshot saved.")

        except Exception as e:
            print("Error:", e)
        finally:
            browser.close()

if __name__ == "__main__":
    verify_frontend()
