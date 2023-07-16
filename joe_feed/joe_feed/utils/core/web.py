import requests
# from joe_feed.utils.core.html import removeAttrExceptHrefSrc
# --------------------------
def webCode(url):
    headers = {'User-Agent': 'Mozilla/5.0 (Windows NT 6.1; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/56.0.2924.76 Safari/537.36'} # This is chrome, you can set whatever browser you like
    response = requests.get(url, headers=headers)
    return response.text
# --------------------------

# def main():
#     # link
#     code = webCode("https://news.yahoo.co.jp/pickup/6441951?source=rss")
#     soup = BeautifulSoup(code, "html.parser")
#     links = soup.select("a")
#     entryLink = ""

#     for lk in links:
#         if lk.text.strip() == "Read the full article":
#             entryLink = lk.get("href")

#     print(entryLink)

#     # full page
#     fullCode = webCode("https://news.yahoo.co.jp/articles/47a0b3713fd0dc1c6109b7f9427a54b73a3cb0cd?source=rss")
#     fullSoup = BeautifulSoup(fullCode, "html.parser")

#     # title
#     title = ""
#     h1s = fullSoup.select("h1")

#     for h in h1s:
#         if h.text.strip() != "Yahoo! News":
#             title = f"<h1>{h.text}</h1>"

#     print(title)

#     # author
#     author = ""
#     footers = fullSoup.select("footer")
#     for ft in footers:
#         if "Last updated" in ft.text.strip():
#             author = removeAttrExceptHrefSrc(str(ft)).replace("<footer>", "").replace("</footer>", "").replace("<!-- --> <!-- -->", " ")
#     print(author)

#     # multi-page
#     pages = 1
#     try:
#         pn = fullSoup.select("span.pagination_number_text")[0].text.replace("page" , "")
#         # print(pn)
#         pages = int(pn)
#     except:
#         pass
#     print(pages)

#     # first page
#     articleBody = ""
#     artbody = fullSoup.select("div[class*=article_body]")[0]
#     articleBody += removeAttrExceptHrefSrc(str(artbody))

#     # other pages
#     # https://news.yahoo.co.jp/articles/b17ec8c63100e0cebd662deebbbd4ea632b4ef87?page=2
#     if pages > 1:
#         for i in range(1, pages):
#             moreCode = webCode(f"{entryLink}?page={i+1}")
#             moreSoup = BeautifulSoup(moreCode, "html.parser")
#             artbody = moreSoup.select("div[class*=article_body]")[0]
#             articleBody += removeAttrExceptHrefSrc(str(artbody))
    
#     print(articleBody)

# --------------------------

if __name__ == '__main__':
    print("web module loaded.")
