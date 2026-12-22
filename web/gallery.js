const get = id => document.getElementById(id);
const frames = [...document.querySelectorAll('#strip a')];
const viewer = document.querySelector('dialog');
let index = 0;

function zoom(actual) {
  get('full').classList.toggle('actual', actual);
  get('zoom').textContent = actual ? 'Fit' : '100%';
  const pan = get('pan');
  pan.scrollTo((pan.scrollWidth - pan.clientWidth)/2, (pan.scrollHeight - pan.clientHeight)/2);
}

function show(next) {
  frames[index].removeAttribute('aria-current');
  index = (next + frames.length) % frames.length;
  const frame = frames[index];
  document.querySelector('.heading small').textContent = 'Series 0' + (index < 10 ? 1 : 2) + ' / 10 renders';
  document.querySelector('.heading h1').innerHTML = (index < 10 ? 'Night<br> Signals' : 'Day<br> Studies') + '<span>.</span>';
  frame.setAttribute('aria-current','true');
  const {title} = frame.dataset;
  const {src, alt} = frame.firstElementChild;
  get('preview').srcset = src.replace('.jpg', '-hd.jpg') + ' 1920w, ' + src + ' 960w';
  get('preview').src = src;
  get('preview').alt = get('caption').textContent = alt;
  get('number').textContent = String(index%10+1).padStart(2,'0') + ' / 10';
  document.querySelector('strong').textContent = title;
  const strip = get('strip');
  strip.scrollLeft = frame.offsetLeft - strip.offsetLeft - (strip.clientWidth-frame.clientWidth)/2;
  if (viewer.open) {
    get('title').textContent = title;
    get('description').textContent = title + ' — ' + alt;
    get('full').alt = alt;
    get('full').src = get('download').href = frame.href;
    zoom(false);
  }
}

frames.forEach((frame,i) => frame.onclick = event => {
  if (event.metaKey || event.ctrlKey || event.shiftKey) return;
  event.preventDefault();
  show(i);
});
document.querySelectorAll('[data-step]').forEach(button => {
  button.onclick = () => show(index + Number(button.dataset.step));
});
get('open').onclick = get('view').onclick = () => {
  viewer.showModal();
  show(index);
};
get('close').onclick = () => viewer.close();
get('zoom').onclick = get('full').onclick = () => zoom(!get('full').classList.contains('actual'));
document.addEventListener('keydown', event => {
  if (event.altKey || event.metaKey || event.ctrlKey) return;
  if (!viewer.open && !event.target.closest('#gallery') && scrollY > get('gallery').offsetHeight/2) return;
  if (viewer.open && get('full').classList.contains('actual') && event.target === get('pan')) return;
  const step = {ArrowLeft:-1, ArrowRight:1}[event.key];
  if (!step) return;
  event.preventDefault();
  show(index + step);
  if (frames.includes(event.target)) frames[index].focus();
});
show(0);
get('night').onclick = () => show(0);
get('day').onclick = () => show(10);
