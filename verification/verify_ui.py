from playwright.sync_api import sync_playwright

def run():
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        page = browser.new_page()
        try:
            print("Navigating to localhost:1420...")
            page.goto("http://localhost:1420")
            print("Waiting for 'SpliceLocal' text...")
            page.wait_for_selector("text=SpliceLocal", timeout=10000)

            # Screenshot
            page.screenshot(path="verification/ui_screenshot.png")
            print("Screenshot taken successfully")
        except Exception as e:
            print(f"Error: {e}")
        finally:
            browser.close()

if __name__ == "__main__":
    run()
