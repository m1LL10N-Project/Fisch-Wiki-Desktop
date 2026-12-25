const pictos=["fish", "rod", "worm", "book-open", "dna", "spear", "harpoon", "map-pin", "ship", "cloud-sun", "calendar-days", "users", "store", "backpack", "ticket", "wand-sparkles", "medal", "paw-print", "flask-conical", "float", "crown", "lantern", "shirt", "smile"]
function ico(n){return '<svg class="ico" aria-hidden="true" focusable="false"><use href="#ic-'+n+'"/></svg>'}
function tabIcon(id){return ico(({2:'star',8:'layout-grid',9:'house',99:'search'})[id]||pictos[names.findIndex((_,k)=>jump(k)===id)]||'book-open')}
function nature(i){return ico(({0:'trees',1:'waves',2:'sun',3:'mountain',33:'sun',34:'cloud-fog',35:'cloud-rain',36:'wind',38:'cloud',39:'sprout',40:'sunrise',41:'leaf',42:'snowflake'})[i]||'map-pin')}
function wikiIcon(slug){return ico(({changelogs:'history',Version_History:'history',Fisch:'gamepad-2',fisch:'gamepad-2','seasonal-events':'calendar-days',gamepasses:'ticket',mechanics:'book-open'})[slug]||pictos[pages.indexOf(slug)]||'external-link')}
const names=['漁獲圖鑑|鱼类图鉴|Fish','魚竿|鱼竿|Fishing Rods','魚餌|鱼饵|Bait','新手攻略|新手攻略|Guide','突變|突变|Mutations','魚叉|鱼叉|Spears','魚叉槍|鱼叉枪|Harpoon Guns','地點|地点|Locations','船隻|船只|Boats','天氣|天气|Weather','活動|活动|Events','遊戲角色|游戏角色|NPCs','商店|商店|Shop','物品|物品|Items','兌換碼|兑换码|Codes','附魔|附魔|Enchanting','徽章|徽章|Badges','夥伴|伙伴|Companions','狀態效果|状态效果|Status Effects','浮標|浮标|Bobbers','稱號|称号|Titles','提燈|提灯|Lanterns','造型|皮肤|Skins','表情動作|表情动作|Emotes']
const pages='bestiary fishing-rods baits mechanics mutations spear-fishing harpoon-guns bestiary boats server-events server-events npcs daily-shop tools codes enchantments badges companions effects bobbers titles lanterns rod-skins emotes'.split(' ')
const direct={0:0,1:1}
const linkWiki=(slug,text)=>'<a href="https://fischipedia.org/wiki/'+slug+'" target="_blank" rel="noopener">'+wikiIcon(slug)+text+' ↗</a>'
const goBtn=(id,text)=>'<button onclick="reset('+id+')" class="'+(tab===id?'active':'')+'">'+tabIcon(id)+text+'</button>'
const jump=i=>direct[i]??10+i
function shell(){
const landing=tab===9
const main=$('article')
main.dataset.home=landing?'yes':'no'
const home=ui('首頁','首页','Main page'),favLabel=t(47)+' '+saved.size
let g=0;const group=(name,body)=>'<div class="panel"><b>'+ico(['compass','flame','wrench','ellipsis','calendar-days','cloud-sun','map-pin'][g++])+name+'</b>'+body+'</div>'
const random=goBtn(0,title(0))+'<button onclick="show(Math.floor(Math.random()*1657))">'+ico("shuffle")+ui('隨機漁獲','随机渔获','Random catch')+'</button>'
const changes='<button type="button" onclick="openVersionHistory()">'+ico('history')+ui('更新日誌','更新日志','Changelogs')+'</button>'
$('nav').innerHTML=group(ui('導覽','导航','Navigation'),goBtn(9,home)+changes+random+goBtn(2,favLabel))+group(ui('熱門','热门','Popular'),[2,8,14,15,0,1,13,7,4,9].map(i=>goBtn(jump(i),local(names[i]))).join(''))+group(ui('工具','工具','Tools'),linkWiki('Special:RecentChanges',ui('最近更改','最近更改','Recent changes'))+goBtn(13,local(names[3])))
$('#right').innerHTML=group(ui('更多','更多','More'),goBtn(2,favLabel)+changes+linkWiki('Fisch',ui('遊戲介紹','游戏介绍','About Fisch'))+linkWiki('Special:RandomRootpage',ui('隨機頁面','随机页面','Random page'))+linkWiki('Special:WhatLinksHere/Fisch_Wiki',ui('哪些頁面引用了這裡','哪些页面引用了这里','What links here'))+linkWiki('Special:RecentChangesLinked/Fisch_Wiki',ui('相關更改','相关更改','Related changes'))+linkWiki('Fisch_Wiki?oldid=195895',ui('歷史快照','历史快照','Permanent link'))+linkWiki('Fisch_Wiki?action=info',ui('頁面資訊','页面信息','Page information'))+linkWiki('Special:Log?page=Fisch_Wiki',ui('頁面日誌','页面日志','Page logs'))+linkWiki('Special:CiteThisPage?page=Fisch_Wiki',ui('引用本頁','引用本页','Cite this page'))+linkWiki('Fisch_Wiki?action=bucket',tr('View buckets'))+'<button onclick="window.print()">'+ico("printer")+ui('列印','打印','Print')+'</button>')
$('#trail').innerHTML=goBtn(9,home)+goBtn(2,favLabel)+'<span></span>'+seasonTrailPill()+changes
$('#welcome').innerHTML='<div class="hero"><i class="mark"></i><h2>'+ui('歡迎來到 Fisch Wiki','欢迎来到 Fisch Wiki','Welcome to Fisch Wiki')+'</h2><small>'+ui('非官方多語言釣魚百科','非官方多语言钓鱼百科','Unofficial multilingual fishing guide')+'</small><div>'+[0,1].map(i=>goBtn(i,[1657,292][i]+' '+title(i))).join('')+'</div></div><div class="intro">'+ui('查找魚類出沒地點、偏好魚餌和天氣，或比較魚竿與船隻。','查找鱼类出没地点、偏好鱼饵和天气，或比较鱼竿与船只。','Find fishing spots, bait and weather preferences, or compare rods and boats.')+goBtn(13,local(names[3]))+'</div>'
$('#matrix').innerHTML=[[0,7],[7,13],[13,19],[19,24]].map(([a,b])=>'<div>'+names.slice(a,b).map((n,k)=>goBtn(jump(a+k),local(n))).join('')+'</div>').join('')
$('#feature').innerHTML=toolsBar()+'<div class="cards">'+[['2.14',ui('上一版本','上一版本','Previous update'),ui('釣魚聖誕節 3 大型活動','钓鱼圣诞节 3 大型活动','Fischmas 3 Event')],['2.15',ui('最新更新','最新更新',"What's new"),ui('版本 2.15.3.1 · 冰封熔爐與歡燈草甸','版本 2.15.3.1 · 冰封熔炉与欢灯草甸','Version 2.15.3.1 · The Frozen Furnace')]].map(([version,tag,x])=>'<button type="button" class="verHeroCard" onclick="openVersion(\''+version+'\')"><div class="vhTop"><b>'+ui('版本 ','版本 ','Version ')+version+'</b><span class="vhTag">'+tag+'</span></div><small>'+x+'</small><span class="vhBtn">'+ui('查看更新日誌','查看更新日志','View changelog')+' ›</span></button>').join('')+'</div><div class="homeExplore"><div id="homeSeasonSlot"></div><div class="exploreSide"><div class="panel"><b>'+ico('cloud-sun')+local(names[9])+'</b><div class="exploreGrid">'+[33,34,35,36].map(i=>'<button type="button" onclick="openHomeTopic(9,'+i+',this)">'+nature(i)+t(i)+'</button>').join('')+'</div></div><div class="panel"><b>'+ico('map-pin')+local(names[7])+'</b><div class="exploreGrid">'+[0,1,2,3].map(i=>'<button type="button" onclick="openHomeTopic(7,'+i+',this)">'+nature(i)+t(i)+'</button>').join('')+'</div></div><div id="homeSeasonHint"></div></div></div>'+mainLinks()
mountSeasonWidget(document.getElementById('homeSeasonSlot'))
updateSeasonHint(document.getElementById('homeSeasonHint'))
updateSeasonTrailPill()
}
function filterFish(i){reset(0);fGrp='all';if(i>=39&&i<=42)fSea=en[i];else q.value=tr(en[i]);render()}
function toolsBar(){return '<div class="toolstrip">'+[['Fish_Value_Calculator','賣魚能賺多少|卖鱼能赚多少|Fish Value Calculator'],['Personal_Aquarium_Calculator','水族箱計算器|水族箱计算器|Personal Aquarium Calculator'],['Required_XP','升級還差多少經驗|升级还差多少经验|Required XP Calculator']].map(([p,v])=>linkWiki('Tools:'+p,local(v))).join('')+'</div>'}
function mainLinks(){
const box=(v,b)=>'<div class="panel"><b>'+local(v)+'</b>'+b+'</div>'
return '<div class="network">'+linkWiki('Fisch_Wiki',ui('即時倒數與原站首頁','实时倒计时与原站首页','Live timers & original homepage'))+linkWiki('Talk:Fisch_Wiki',ui('討論','讨论','Discussion'))+linkWiki('Fisch_Wiki?action=history',ui('頁面歷史','页面历史','Page history'))+'</div><div class="panes resources">'+box('版本記錄|版本记录|Updates',['2.15.3.1','2.15.3','2.15.2','2.15.1','2.15.0','2.14.2','2.14.0','2.13.0','2.0.0','1.0'].map(v=>'<button type="button" onclick="openVersion(\''+v+'\')">'+ico('history')+ui('版本 ','版本 ','Version ')+v+'</button>').join('')+'<button type="button" class="allVerBtn" onclick="openVersionHistory()">'+ico('history')+ui('查看全部版本 (1.0 – 2.15)','查看全部版本 (1.0 – 2.15)','See all updates (1.0 – 2.15)')+' ›</button>')+box('活動與商店|活动与商店|Events & Shop',['Mosslurker','Narwhal_Migration','Dreadfin','Daily_Shop','FischFright_3','Events','Fisch_Wiki'].map(k=>linkWiki(k,tr(k.replaceAll('_',' ')))).join(''))+box('編輯指南|编辑指南|Editing guidelines',['Official_Fisch_Wiki:Guidelines','Official_Fisch_Wiki:Manual_of_Style','Official_Fisch_Wiki:Images_Policy','Category:Page_Layout_Guides','Help:Contributing'].map(x=>linkWiki(x,tr(x.split(':')[1].replaceAll('_',' ')))).join(''))+'</div><div class="network">'+[['Game','www.roblox.com/games/16732694052'],['Community','www.roblox.com/communities/7381705/Fisching'],['Discord','discord.gg/fisch'],['Wiki Discord','discord.gg/fischwiki'],['X','x.com/FischOnROBLOX'],['YouTube','www.youtube.com/@FischONRoblox']].map(([a,b])=>'<a target="_blank" rel="noopener" href="https://'+b+'">'+tr(a)+' ↗</a>').join('')+'</div>'
}

function openHomeTopic(pi,i,node){
 const index=getPageItems(pi).findIndex(item=>item.name===en[i])
 if(index>=0)openPageEntry(pi,index,node)
 else reset(jump(pi))
}
