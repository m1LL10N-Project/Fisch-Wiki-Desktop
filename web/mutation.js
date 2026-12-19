const mLex={
'Mutations':'一般突變|普通突变','Attributes':'特殊屬性|特殊属性','Event Mutations':'活動突變|活动突变','Limited Mutations':'限時突變|限时突变','Admin Mutations':'管理員突變|管理员突变','Exclusive Mutations':'專屬突變|专属突变','Natural':'自然釣獲|自然钓获','Fishing Rods':'魚竿|鱼竿','Fishing Rod':'魚竿|鱼竿','Companions':'夥伴|伙伴','Harpoon Guns':'魚叉槍|鱼叉枪','Spears':'魚矛|鱼矛','Localized Events':'區域活動|区域活动','Admin Event':'管理員活動|管理员活动','Admin Events':'管理員活動|管理员活动','Weather':'天氣|天气','Bait':'魚餌|鱼饵','Baits':'魚餌|鱼饵','Codes':'兌換碼|兑换码','Status Effects':'狀態效果|状态效果','Appraisal':'鑑定|鉴定','Accessories':'配件|配件','Enchants':'附魔|附魔','Enchantment':'附魔|附魔','Enchantments':'附魔|附魔','Treasure Chests':'寶箱|宝箱','Abundances':'魚群密集區|鱼群密集区','NPCs':'遊戲角色|游戏角色','Yes':'是|是','No':'否|否','Aether':'以太|以太','Miraculous':'奇蹟|奇迹','Northstarry':'北極星光|北极星光','Ascended':'昇華|升华','Darkheart':'暗黑之心|暗黑之心','Sizes':'體型|体型','Unsellable':'不可出售|不可出售','Pancake':'薄餅|薄饼','Putrid':'腐臭|腐臭','Surreal':'超現實|超现实','Glitched':'故障|故障'}
const mutId=new Map(mutations.map((m,i)=>[m.url,i]))

const view=document.createElement('div')
view.id='mutationView'
$('article').append(view)
let selected=-1,originScroll=0,originLang=0,originRow=null
const mx=s=>L===2?s:mLex[s]?.split('|')[L]??tr(s)
const mt=s=>escapeText(L===2?s:mutTranslations[s]?.[L]??s)
const mName=m=>mx(m.name)===m.name?m.name:mx(m.name)+' · '+m.name
function bindMutations(i){
 const body=grid.querySelector('.wikiBody')
 if(!body)return
 if(i===4){
  const table=body.querySelectorAll('table')[2]
  for(const [idx,row] of Array.from(table.rows).slice(2).entries()){
   const m=mutations[idx]
   row.dataset.mut=idx;row.classList.add('mutRow')
   const a=row.cells[1].querySelector('a')
   if(a){a.textContent=mName(m);a.setAttribute('aria-label',mName(m));a.title=ui('查看突變詳情','查看突变详情','View details');a.setAttribute('role','button')}
   row.cells[2].textContent=mx(m.fields.Type)
   if(m.fields.Source)row.cells[3].textContent=m.fields.Source.split(', ').map(mx).join(L===2?', ':'、')
   row.cells[0].querySelector('a')?.setAttribute('tabindex','-1')
   row.cells[1].insertAdjacentHTML('beforeend','<span class="goArrow" aria-hidden="true"> ›</span>')
  }
 }
 for(const a of body.querySelectorAll('a[href]')){
  const id=mutId.get(a.getAttribute('href'))
  if(id!==undefined){a.dataset.mut=id;a.removeAttribute('target');a.setAttribute('role','button')}
 }
}
grid.addEventListener('click',e=>{
 const hit=e.target.closest('[data-mut]')
 if(!hit)return
 if(hit.tagName==='TR'&&e.target.closest('a')&&e.target.closest('td')?.cellIndex>1)return
 e.preventDefault()
 openMutation(Number(hit.dataset.mut),hit)
})
grid.addEventListener('keydown',e=>{
 const a=e.target.closest('a[data-mut]')
 if(e.key===' '&&a){e.preventDefault();a.click()}
})
function closeMutation(restore=true){
 if(selected<0)return
 document.getElementById('mutCategories')?.remove();selected=-1;delete $('article').dataset.mutation;view.replaceChildren()
 if(!restore)return
 if(originLang!==L)init()
 window.scrollTo(0,originScroll)
 if(originRow?.isConnected)originRow.focus({preventScroll:true})
}
function openMutation(i,node){
 if(!mutations[i])return
 if(selected<0){originScroll=window.scrollY;originLang=L;originRow=node?.closest?.('tr')?.cells[1]?.querySelector('a')||node||document.activeElement}
 selected=i
 $('article').dataset.mutation='yes'
 drawMutation()
 window.scrollTo(0,0)
 view.querySelector('h1').focus({preventScroll:true})
}
function introFor(i,m){
 if(L===2)return escapeText(m.intro.join(' '))
 const text={
 0:['以太突變讓魚的售價變成原來的 15 倍。魚身呈半透明的淺藍色，中央有一個發白光的漩渦，周圍環繞著淡藍色光點。','以太突变让鱼的售价变成原来的 15 倍。鱼身呈半透明的浅蓝色，中央有一个发白光的漩涡，周围环绕着淡蓝色光点。'],
 1:['奇蹟突變讓魚的售價變成原來的 12.25 倍。魚身會在不同深淺的淡黃色之間變化，部分位置會發出亮黃色的光。','奇迹突变让鱼的售价变成原来的 12.25 倍。鱼身会在不同深浅的淡黄色之间变化，部分位置会发出亮黄色的光。'],
 395:['體型取決於魚的重量。體型標記本身不會額外增加售價。','体型取决于鱼的重量。体型标记本身不会额外增加售价。'],
 402:['這種魚不能出售，也不能鑑定。外觀沒有改變。','这种鱼不能出售，也不能鉴定。外观没有改变。'],
 405:['每次加入伺服器時，售價倍數會在 0 到 8 倍之間隨機變化。','每次加入服务器时，售价倍数会在 0 到 8 倍之间随机变化。']
 }
 if(text[i])return text[i][L]
 const value=m.fields.Value,amount=Number(value.replace('×',''))
 let s=ui('售價倍數為 ','售价倍数为 ','')+value+'。'
 if(amount>0){s=ui('只計算這個效果時，原價 100 C$ 的魚能賣 ','只计算这个效果时，原价 100 C$ 的鱼能卖 ','')+Number((amount*100).toFixed(3)).toLocaleString('en-US')+' C$（'+value+'）。'}
 if(m.fields.Source)s+=ui('取得途徑包括','获取途径包括','')+m.fields.Source.split(', ').map(mx).join('、')+'。'
 return escapeText(s)
}
function drawMutation(){
 const i=selected,m=mutations[i],f=m.fields,E=escapeText
 const heading=ui('突變','突变','Mutations')
 const title=E(mName(m))
 const url=E(m.url)
 const release=E(m.release.replace('Released in Version ',''))
 const appraise=f.Appraisable.replace(/^Yes/,mx('Yes')).replace(/^No/,mx('No')).replace('Varying Chance',ui('機率不固定','概率不固定','Varying chance'))
 const fact=(label,val)=>val?'<div><dt>'+label+'</dt><dd>'+E(val)+'</dd></div>':''
 const colors=m.colors.map(c=>'<span><i style="background:'+c+'"></i>'+c+'</span>').join('')
 const pic=m.art?'<img class="mutPic" src="'+m.art+'" alt="'+title+'">':'<div class="paletteOnly">'+colors+'</div>'
 document.getElementById('mutCategories')?.remove()
 $('#right').insertAdjacentHTML('afterbegin','<div class="panel" id="mutCategories"><b>'+ui('分類','分类','Categories')+'</b><button onclick="reset(14)">'+E(mx(f.Type))+'</button><span>'+ui('鑑定','鉴定','Appraisal')+' · '+E(appraise)+'</span><a target="_blank" rel="noopener" href="https://fischipedia.org/wiki/Version_'+release+'">Version '+release+' ↗</a></div>')
 const sources=f.Source?.split(', ').map(mx).join(L===2?', ':'、')
 const note=i===0?ui('這裡介紹的是以太突變。要找同名地點，請看','这里介绍的是以太突变。要找同名地点，请看','This is the mutation. For the sublocation, see')+' '+linkWiki('Vertigo#Aether','Vertigo § Aether'):m.inactive?ui('原站標示目前已無法取得，以下為過去的取得方式。','原站标明目前已无法获得，以下是过去的获取方式。','No longer obtainable. Methods below are historical.'):mx(f.Type)+' · '+ui('首次出現於版本 ','首次出现于版本 ','Released in version ')+release
 const how=m.how.map(([x,sub])=>'<li>'+mt(x)+(sub.length?'<ul>'+sub.map(y=>'<li>'+mt(y)+'</li>').join('')+'</ul>':'')+'</li>').join('')
 const changes=m.hist.map(([v,items])=>'<div><b>'+E(v.replace(/^Version /,ui('版本 ','版本 ','Version ')))+'</b><ul>'+items.map(x=>'<li>'+mt(x)+'</li>').join('')+'</ul></div>').join('')
 const external=(u,text)=>'<a target="_blank" rel="noopener" href="'+u+'">'+text+' ↗</a>'
 view.innerHTML='<div class="mutTop"><button onclick="closeMutation()">← '+ui('返回','返回','Back')+'</button><button onclick="reset(14)">'+heading+'</button><span></span><button onclick="openMutation('+(i+406)%407+')">‹ '+ui('上一個','上一个','Prev')+'</button><button onclick="openMutation('+(i+1)%407+')">'+ui('下一個','下一个','Next')+' ›</button></div>'+
 '<h1 tabindex="-1">'+title+'</h1><div class="mutLinks"><strong>'+ui('條目','条目','Page')+'</strong>'+external(url.replace('/wiki/','/wiki/Talk:'),ui('討論','讨论','Discussion'))+'<span></span>'+external(url,ui('查看原文','查看原文','Source'))+external(url+'?action=history',ui('編輯記錄','编辑记录','History'))+'</div>'+
 '<div class="mutNote">'+note+'</div><div class="mutLayout"><div class="mutAside"><h3>'+title+'</h3>'+pic+'<small>'+(m.art?ui('突變外觀示例','突变外观示例','Appearance preview'):ui('原站暫無示例圖，以上為文字配色。','原站暂无示例图，以上为文字配色。','No image available. Text colors shown.'))+'</small><dl>'+
 fact(ui('類型','类型','Type'),mx(f.Type))+fact(ui('來源','来源','Source'),sources)+fact(ui('售價倍數','售价倍数','Value'),f.Value)+fact(ui('優先級','优先级','Priority'),f.Priority||'0')+fact(ui('可透過鑑定取得','可通过鉴定获得','Appraisable'),appraise)+fact(ui('可出現在游動魚上','可出现在游动鱼上','Roams'),f.Roams&&mx(f.Roams))+fact(ui('游動速度','游动速度','Speed'),f.Speed)+fact(ui('隨機外觀','随机外观','Randomized'),f.Randomized)+'</dl>'+(m.art?'<h3>'+ui('文字配色','文字配色','Text colors')+'</h3><div class="mutColors">'+colors+'</div>':'')+'</div>'+
 '<div class="mutCopy"><div class="mutIntro">'+introFor(i,m)+'</div>'+(L===2?'':'<details><summary>'+ui('查看英文介紹','查看英文介绍','Introduction')+'</summary>'+E(m.intro.join(' '))+'</details>')+
 '<h2>'+ui('怎麼取得','怎么获得','Obtainment')+'</h2><ul class="methods">'+how+'</ul>'+(m.rate!=='✗'&&f.Appraisable==='No'?'<div class="mutNote">'+ui('總表曾列出鑑定機率 ','总表曾列出鉴定概率 ','Overview lists ')+E(m.rate)+ui('，但詳情頁標為不可鑑定，請留意活動限制。','，但详情页标为不可鉴定，请留意活动限制。','; detail page marks it unavailable. Check event restrictions.')+'</div>':'')+
 '<h2>'+ui('更新記錄','更新记录','Change history')+'</h2>'+ui('首次加入遊戲：','首次加入游戏：','Released in ')+external('https://fischipedia.org/wiki/Version_'+release,'Version '+release)+'<div class="mutHistory">'+(changes||'<div>'+ui('原站沒有列出其他更新。','原站没有列出其他更新。','No further changes listed.')+'</div>')+'</div></div></div>'
}
