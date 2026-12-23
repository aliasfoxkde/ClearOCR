(() => {
"use strict";
const MAX_BYTES=12*1024*1024,MAX_FILES=20;
const SUPPORTED=new Set(["png","jpg","jpeg","webp","bmp","tif","tiff"]);
const queue=[];let toastTimer=null,activeView="workspace";
const $=(id)=>document.getElementById(id);
const fileInput=$("file-input"),dropzone=$("dropzone"),fileList=$("file-list"),emptyState=$("empty-file-state");
const queueCount=$("queue-count"),queueSize=$("queue-size"),clearButton=$("clear-files"),runButton=$("recognize-button"),toast=$("toast");
const threshold=$("threshold"),thresholdOutput=$("threshold-output");
function formatBytes(n){return n<1024?n+" B":n<1048576?(n/1024).toFixed(0)+" KB":(n/1048576).toFixed(1)+" MB";}
function extension(file){const p=file.name.toLowerCase().split(".");return p.length>1?p.pop():"";}
function notify(message){toast.textContent=message;toast.hidden=false;clearTimeout(toastTimer);toastTimer=setTimeout(()=>toast.hidden=true,4200);}
function revoke(item){if(item.url)URL.revokeObjectURL(item.url);}
function validate(file){if(!SUPPORTED.has(extension(file)))return "This file format is not in the preview's supported raster list.";if(!file.size)return "This file is empty.";if(file.size>MAX_BYTES)return "This file exceeds the 12 MiB preview limit.";return "";}
function makeRow(item,index){
 const li=document.createElement("li");li.className="file-row";
 const thumb=document.createElement("span");thumb.className="file-thumb";thumb.setAttribute("aria-hidden","true");
 if(item.url){const img=document.createElement("img");img.src=item.url;img.alt="";img.loading="lazy";img.onerror=()=>{img.remove();thumb.textContent="▧";};thumb.appendChild(img);}else thumb.textContent="▧";
 const info=document.createElement("span");info.className="file-info";const name=document.createElement("strong");name.textContent=item.file.name;
 const meta=document.createElement("small");meta.textContent=formatBytes(item.file.size)+(item.dims?" · "+item.dims:"");info.append(name,meta);
 const state=document.createElement("span");state.className="file-status";state.textContent="LOCAL";
 const remove=document.createElement("button");remove.type="button";remove.className="remove-file";remove.textContent="×";remove.setAttribute("aria-label","Remove "+item.file.name);
 remove.addEventListener("click",()=>{revoke(item);queue.splice(index,1);renderQueue();notify("Removed "+item.file.name+" from this local preview.");});
 li.append(thumb,info,state,remove);return li;
}
function renderQueue(){
 fileList.replaceChildren();if(!queue.length)fileList.appendChild(emptyState);else queue.forEach((item,i)=>fileList.appendChild(makeRow(item,i)));
 queueCount.textContent=String(queue.length);const bytes=queue.reduce((s,x)=>s+x.file.size,0);
 queueSize.textContent=queue.length?formatBytes(bytes)+" total":"No files selected";clearButton.disabled=!queue.length;runButton.disabled=!queue.length;
}
async function addFiles(files){
 const incoming=Array.from(files||[]);if(!incoming.length)return;let accepted=0;
 for(const file of incoming){
  if(queue.length>=MAX_FILES){notify("The preview queue is limited to "+MAX_FILES+" files.");break;}
  const error=validate(file);if(error){notify(file.name+": "+error);continue;}
  if(queue.some(x=>x.file.name===file.name&&x.file.size===file.size&&x.file.lastModified===file.lastModified))continue;
  const url=URL.createObjectURL(file);queue.push({file,url,dims:""});accepted++;
 }
 renderQueue();if(accepted)notify(accepted+" file"+(accepted===1?"":"s")+" added. Contents remain in this browser preview.");fileInput.value="";
}
function setView(view){
 activeView=view;
 document.querySelectorAll("[data-view]").forEach(btn=>{const on=btn.dataset.view===view;btn.classList.toggle("active",on);if(btn.matches(".nav-item")){if(on)btn.setAttribute("aria-current","page");else btn.removeAttribute("aria-current");}});
 document.querySelectorAll("[data-view-panel]").forEach(panel=>{const on=panel.dataset.viewPanel===view;panel.hidden=!on;panel.classList.toggle("active",on);});
 window.scrollTo({top:0,behavior:matchMedia("(prefers-reduced-motion: reduce)").matches?"auto":"smooth"});
}
document.querySelectorAll("[data-view]").forEach(btn=>btn.addEventListener("click",()=>setView(btn.dataset.view)));
document.querySelectorAll("[data-go]").forEach(btn=>btn.addEventListener("click",()=>setView(btn.dataset.go)));
$("browse-files").addEventListener("click",()=>fileInput.click());
dropzone.addEventListener("click",e=>{if(!e.target.closest("button"))fileInput.click();});
dropzone.addEventListener("keydown",e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();fileInput.click();}});
fileInput.addEventListener("change",()=>addFiles(fileInput.files));
["dragenter","dragover"].forEach(name=>dropzone.addEventListener(name,e=>{e.preventDefault();dropzone.classList.add("dragging");}));
["dragleave","drop"].forEach(name=>dropzone.addEventListener(name,e=>{e.preventDefault();dropzone.classList.remove("dragging");}));
dropzone.addEventListener("drop",e=>addFiles(e.dataTransfer&&e.dataTransfer.files));
clearButton.addEventListener("click",()=>{queue.forEach(revoke);queue.length=0;renderQueue();notify("The preview queue has been cleared.");});
runButton.addEventListener("click",()=>notify("OCR is not connected in this interface preview. No recognition was run and no files were uploaded."));
threshold.addEventListener("input",()=>{thresholdOutput.value=Number(threshold.value).toFixed(2);});
function toggleTheme(){const light=document.body.classList.toggle("light");try{localStorage.setItem("clearocr-preview-theme",light?"light":"dark");}catch(_){}}
$("theme-toggle").addEventListener("click",toggleTheme);$("theme-toggle-settings").addEventListener("click",toggleTheme);
try{if(localStorage.getItem("clearocr-preview-theme")==="light")document.body.classList.add("light");}catch(_){}
window.addEventListener("pagehide",()=>queue.forEach(revoke));
window.addEventListener("keydown",e=>{if((e.ctrlKey||e.metaKey)&&e.key==="Enter"&&activeView==="workspace"){e.preventDefault();if(!runButton.disabled)runButton.click();}});
renderQueue();
})();