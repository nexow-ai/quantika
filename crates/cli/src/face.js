(()=>{var qh={debug:0,info:1,warn:2,error:3},Dg=new Set(["apikey","apisecret","secret","clientsecret","token","accesstoken","refreshtoken","authtoken","idtoken","sessiontoken","bearertoken","password","passphrase","privatekey","credential","credentials","authorization"]),Yh="[redacted]",Lg=8;function Ug(i){return Dg.has(i.toLowerCase().replace(/[_\-\s]/g,""))}function Ng(i){if(typeof i!="object"||i===null)return!1;let e=Object.getPrototypeOf(i);return e===Object.prototype||e===null}function lo(i,e=0,t=new WeakSet){if(e>Lg)return i;if(Array.isArray(i))return t.has(i)?"[circular]":(t.add(i),i.map(s=>lo(s,e+1,t)));if(!Ng(i))return i;if(t.has(i))return"[circular]";t.add(i);let n={};for(let[s,r]of Object.entries(i))n[s]=Ug(s)?Yh:lo(r,e+1,t);return n}var Fg=class{config={level:"info",prefix:"[Kwami]"};setLevel(i){this.config.level=i}setPrefix(i){this.config.prefix=i}shouldLog(i){return qh[i]>=qh[this.config.level]}scrub(i){return i.map(e=>lo(e))}debug(...i){this.shouldLog("debug")&&console.debug(this.config.prefix,...this.scrub(i))}info(...i){this.shouldLog("info")&&console.info(this.config.prefix,...this.scrub(i))}warn(...i){this.shouldLog("warn")&&console.warn(this.config.prefix,...this.scrub(i))}error(...i){this.shouldLog("error")&&console.error(this.config.prefix,...this.scrub(i))}},nt=new Fg;var On={LEFT:0,MIDDLE:1,RIGHT:2,ROTATE:0,DOLLY:1,PAN:2},Bn={ROTATE:0,PAN:1,DOLLY_PAN:2,DOLLY_ROTATE:3},Eu=0,ic=1,Au=2;var kr=1,da=2,Ys=3,Yi=0,Zt=1,Wt=2,mn=0,Zs=1,Lt=2,nc=3,sc=4,Cu=5;var ls=100,Ru=101,Pu=102,Iu=103,Du=104,Lu=200,Uu=201,Nu=202,Fu=203,rc=204,oc=205,ku=206,zu=207,Ou=208,Bu=209,Hu=210,Vu=211,Gu=212,Wu=213,Xu=214,zo=0,Oo=1,Bo=2,Ps=3,Ho=4,Vo=5,Go=6,Wo=7,ac=0,qu=1,Yu=2,Ni=0,zr=1,Or=2,Br=3,gn=4,Hr=5,Vr=6,Gr=7;var lc=300,cs=301,Ks=302,fa=303,pa=304,Is=1e3,vi=1001,Ds=1002,Pt=1003,ma=1004;var hs=1005;var _t=1006,js=1007;var di=1008;var ii=1009,cc=1010,hc=1011,$s=1012,ga=1013,Gi=1014,Wi=1015,Ut=1016,va=1017,xa=1018,us=1020,uc=35902,dc=35899,fc=1021,pc=1022,Ci=1023,cn=1026,vn=1027,Wr=1028,ya=1029,Hn=1030,_a=1031;var Ma=1033,Xr=33776,qr=33777,Yr=33778,Zr=33779,Sa=35840,ba=35841,wa=35842,Ta=35843,Ea=36196,Aa=37492,Ca=37496,Ra=37488,Pa=37489,Kr=37490,Ia=37491,Da=37808,La=37809,Ua=37810,Na=37811,Fa=37812,ka=37813,za=37814,Oa=37815,Ba=37816,Ha=37817,Va=37818,Ga=37819,Wa=37820,Xa=37821,qa=36492,Ya=36494,Za=36495,Ka=36283,ja=36284,jr=36285,$a=36286;var ss=2300,Ls=2301,ko=2302,ql=2303,Yl=2400,Zl=2401,Kl=2402;var Zu=3200;var mc=0,Ku=1,fi="",ci="srgb",gr="srgb-linear",vr="linear",st="srgb";var an=7680,Ja=7681;var $r=519,ju=512,$u=513,Ju=514,gc=515,Qu=516,ed=517,vc=518,xc=519,td=35044,Qa=35048;var yc="300 es",Ui=2e3,Us=2001;function kg(i){for(let e=i.length-1;e>=0;--e)if(i[e]>=65535)return!0;return!1}function zg(i){return ArrayBuffer.isView(i)&&!(i instanceof DataView)}function xr(i){return document.createElementNS("http://www.w3.org/1999/xhtml",i)}function id(){let i=xr("canvas");return i.style.display="block",i}var Zh={},Ns=null;function _c(...i){let e="THREE."+i.shift();Ns?Ns("log",e,...i):console.log(e,...i)}function nd(i){let e=i[0];if(typeof e=="string"&&e.startsWith("TSL:")){let t=i[1];t&&t.isStackTrace?i[0]+=" "+t.getLocation():i[1]='Stack trace not available. Enable "THREE.Node.captureStackTrace" to capture stack traces.'}return i}function Ue(...i){i=nd(i);let e="THREE."+i.shift();if(Ns)Ns("warn",e,...i);else{let t=i[0];t&&t.isStackTrace?console.warn(t.getError(e)):console.warn(e,...i)}}function Fe(...i){i=nd(i);let e="THREE."+i.shift();if(Ns)Ns("error",e,...i);else{let t=i[0];t&&t.isStackTrace?console.error(t.getError(e)):console.error(e,...i)}}function pr(...i){let e=i.join(" ");e in Zh||(Zh[e]=!0,Ue(...i))}function sd(i,e,t){return new Promise(function(n,s){function r(){switch(i.clientWaitSync(e,i.SYNC_FLUSH_COMMANDS_BIT,0)){case i.WAIT_FAILED:s();break;case i.TIMEOUT_EXPIRED:setTimeout(r,t);break;default:n()}}setTimeout(r,t)})}var rd={[zo]:zo,[Bo]:Go,[Ho]:Ho,[Ps]:Vo,[Oo]:Oo,[Go]:Bo,[Wo]:Wo,[Vo]:Ps},Hi=class{addEventListener(e,t){this._listeners===void 0&&(this._listeners={});let n=this._listeners;n[e]===void 0&&(n[e]=[]),n[e].indexOf(t)===-1&&n[e].push(t)}hasEventListener(e,t){let n=this._listeners;return n===void 0?!1:n[e]!==void 0&&n[e].indexOf(t)!==-1}removeEventListener(e,t){let n=this._listeners;if(n===void 0)return;let s=n[e];if(s!==void 0){let r=s.indexOf(t);r!==-1&&s.splice(r,1)}}dispatchEvent(e){let t=this._listeners;if(t===void 0)return;let n=t[e.type];if(n!==void 0){e.target=this;let s=n.slice(0);for(let r=0,o=s.length;r<o;r++)s[r].call(this,e);e.target=null}}},Qt=["00","01","02","03","04","05","06","07","08","09","0a","0b","0c","0d","0e","0f","10","11","12","13","14","15","16","17","18","19","1a","1b","1c","1d","1e","1f","20","21","22","23","24","25","26","27","28","29","2a","2b","2c","2d","2e","2f","30","31","32","33","34","35","36","37","38","39","3a","3b","3c","3d","3e","3f","40","41","42","43","44","45","46","47","48","49","4a","4b","4c","4d","4e","4f","50","51","52","53","54","55","56","57","58","59","5a","5b","5c","5d","5e","5f","60","61","62","63","64","65","66","67","68","69","6a","6b","6c","6d","6e","6f","70","71","72","73","74","75","76","77","78","79","7a","7b","7c","7d","7e","7f","80","81","82","83","84","85","86","87","88","89","8a","8b","8c","8d","8e","8f","90","91","92","93","94","95","96","97","98","99","9a","9b","9c","9d","9e","9f","a0","a1","a2","a3","a4","a5","a6","a7","a8","a9","aa","ab","ac","ad","ae","af","b0","b1","b2","b3","b4","b5","b6","b7","b8","b9","ba","bb","bc","bd","be","bf","c0","c1","c2","c3","c4","c5","c6","c7","c8","c9","ca","cb","cc","cd","ce","cf","d0","d1","d2","d3","d4","d5","d6","d7","d8","d9","da","db","dc","dd","de","df","e0","e1","e2","e3","e4","e5","e6","e7","e8","e9","ea","eb","ec","ed","ee","ef","f0","f1","f2","f3","f4","f5","f6","f7","f8","f9","fa","fb","fc","fd","fe","ff"],Kh=1234567,Cs=Math.PI/180,Fs=180/Math.PI;function Js(){let i=Math.random()*4294967295|0,e=Math.random()*4294967295|0,t=Math.random()*4294967295|0,n=Math.random()*4294967295|0;return(Qt[i&255]+Qt[i>>8&255]+Qt[i>>16&255]+Qt[i>>24&255]+"-"+Qt[e&255]+Qt[e>>8&255]+"-"+Qt[e>>16&15|64]+Qt[e>>24&255]+"-"+Qt[t&63|128]+Qt[t>>8&255]+"-"+Qt[t>>16&255]+Qt[t>>24&255]+Qt[n&255]+Qt[n>>8&255]+Qt[n>>16&255]+Qt[n>>24&255]).toLowerCase()}function Ze(i,e,t){return Math.max(e,Math.min(t,i))}function Mc(i,e){return(i%e+e)%e}function Og(i,e,t,n,s){return n+(i-e)*(s-n)/(t-e)}function Bg(i,e,t){return i!==e?(t-i)/(e-i):0}function mr(i,e,t){return(1-t)*i+t*e}function Hg(i,e,t,n){return mr(i,e,1-Math.exp(-t*n))}function Vg(i,e=1){return e-Math.abs(Mc(i,e*2)-e)}function Gg(i,e,t){return i<=e?0:i>=t?1:(i=(i-e)/(t-e),i*i*(3-2*i))}function Wg(i,e,t){return i<=e?0:i>=t?1:(i=(i-e)/(t-e),i*i*i*(i*(i*6-15)+10))}function Xg(i,e){return i+Math.floor(Math.random()*(e-i+1))}function qg(i,e){return i+Math.random()*(e-i)}function Yg(i){return i*(.5-Math.random())}function Zg(i){i!==void 0&&(Kh=i);let e=Kh+=1831565813;return e=Math.imul(e^e>>>15,e|1),e^=e+Math.imul(e^e>>>7,e|61),((e^e>>>14)>>>0)/4294967296}function Kg(i){return i*Cs}function jg(i){return i*Fs}function $g(i){return i>0&&Number.isInteger(i)&&2**Math.round(Math.log2(i))===i}function Jg(i){return Math.pow(2,Math.ceil(Math.log(i)/Math.LN2))}function Sc(i){return Math.pow(2,Math.floor(Math.log(i)/Math.LN2))}function Qg(i,e,t,n,s){let r=Math.cos,o=Math.sin,a=r(t/2),l=o(t/2),c=r((e+n)/2),h=o((e+n)/2),d=r((e-n)/2),u=o((e-n)/2),f=r((n-e)/2),g=o((n-e)/2);switch(s){case"XYX":i.set(a*h,l*d,l*u,a*c);break;case"YZY":i.set(l*u,a*h,l*d,a*c);break;case"ZXZ":i.set(l*d,l*u,a*h,a*c);break;case"XZX":i.set(a*h,l*g,l*f,a*c);break;case"YXY":i.set(l*f,a*h,l*g,a*c);break;case"ZYZ":i.set(l*g,l*f,a*h,a*c);break;default:Ue("MathUtils: .setQuaternionFromProperEuler() encountered an unknown order: "+s)}}function bc(i){switch(i.constructor){case Uint32Array:return 4294967295;case Uint16Array:return 65535;case Uint8Array:case Uint8ClampedArray:return 255;case Int32Array:return 2147483647;case Int16Array:return 32767;case Int8Array:return 127;default:return}}function od(i,e){if(e.constructor===Float32Array)return i;let t=bc(e);if(t===void 0)throw new Error("THREE.MathUtils: Invalid component type.");return Math.max(i/t,-1)}function ad(i,e){if(e.constructor===Float32Array)return i;let t=bc(e);if(t===void 0)throw new Error("THREE.MathUtils: Invalid component type.");return Math.round(i*t)}var Oe={DEG2RAD:Cs,RAD2DEG:Fs,generateUUID:Js,clamp:Ze,euclideanModulo:Mc,mapLinear:Og,inverseLerp:Bg,lerp:mr,damp:Hg,pingpong:Vg,smoothstep:Gg,smootherstep:Wg,randInt:Xg,randFloat:qg,randFloatSpread:Yg,seededRandom:Zg,degToRad:Kg,radToDeg:jg,isPowerOfTwo:$g,ceilPowerOfTwo:Jg,floorPowerOfTwo:Sc,setQuaternionFromProperEuler:Qg,normalize:ad,denormalize:od},oe=class{static{this.prototype.isVector2=!0}constructor(e=0,t=0){this.x=e,this.y=t}get width(){return this.x}set width(e){this.x=e}get height(){return this.y}set height(e){this.y=e}set(e,t){return this.x=e,this.y=t,this}setScalar(e){return this.x=e,this.y=e,this}setX(e){return this.x=e,this}setY(e){return this.y=e,this}setComponent(e,t){switch(e){case 0:this.x=t;break;case 1:this.y=t;break;default:throw new Error("THREE.Vector2: index is out of range: "+e)}return this}getComponent(e){switch(e){case 0:return this.x;case 1:return this.y;default:throw new Error("THREE.Vector2: index is out of range: "+e)}}clone(){return new this.constructor(this.x,this.y)}copy(e){return this.x=e.x,this.y=e.y,this}add(e){return this.x+=e.x,this.y+=e.y,this}addScalar(e){return this.x+=e,this.y+=e,this}addVectors(e,t){return this.x=e.x+t.x,this.y=e.y+t.y,this}addScaledVector(e,t){return this.x+=e.x*t,this.y+=e.y*t,this}sub(e){return this.x-=e.x,this.y-=e.y,this}subScalar(e){return this.x-=e,this.y-=e,this}subVectors(e,t){return this.x=e.x-t.x,this.y=e.y-t.y,this}multiply(e){return this.x*=e.x,this.y*=e.y,this}multiplyScalar(e){return this.x*=e,this.y*=e,this}divide(e){return this.x/=e.x,this.y/=e.y,this}divideScalar(e){return this.multiplyScalar(1/e)}applyMatrix3(e){let t=this.x,n=this.y,s=e.elements;return this.x=s[0]*t+s[3]*n+s[6],this.y=s[1]*t+s[4]*n+s[7],this}min(e){return this.x=Math.min(this.x,e.x),this.y=Math.min(this.y,e.y),this}max(e){return this.x=Math.max(this.x,e.x),this.y=Math.max(this.y,e.y),this}clamp(e,t){return this.x=Ze(this.x,e.x,t.x),this.y=Ze(this.y,e.y,t.y),this}clampScalar(e,t){return this.x=Ze(this.x,e,t),this.y=Ze(this.y,e,t),this}clampLength(e,t){let n=this.length();return this.divideScalar(n||1).multiplyScalar(Ze(n,e,t))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this}negate(){return this.x=-this.x,this.y=-this.y,this}dot(e){return this.x*e.x+this.y*e.y}cross(e){return this.x*e.y-this.y*e.x}lengthSq(){return this.x*this.x+this.y*this.y}length(){return Math.sqrt(this.x*this.x+this.y*this.y)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)}normalize(){return this.divideScalar(this.length()||1)}angle(){return Math.atan2(-this.y,-this.x)+Math.PI}angleTo(e){let t=Math.sqrt(this.lengthSq()*e.lengthSq());if(t===0)return Math.PI/2;let n=this.dot(e)/t;return Math.acos(Ze(n,-1,1))}distanceTo(e){return Math.sqrt(this.distanceToSquared(e))}distanceToSquared(e){let t=this.x-e.x,n=this.y-e.y;return t*t+n*n}manhattanDistanceTo(e){return Math.abs(this.x-e.x)+Math.abs(this.y-e.y)}setLength(e){return this.normalize().multiplyScalar(e)}lerp(e,t){return this.x+=(e.x-this.x)*t,this.y+=(e.y-this.y)*t,this}lerpVectors(e,t,n){return this.x=e.x+(t.x-e.x)*n,this.y=e.y+(t.y-e.y)*n,this}equals(e){return e.x===this.x&&e.y===this.y}fromArray(e,t=0){return this.x=e[t],this.y=e[t+1],this}toArray(e=[],t=0){return e[t]=this.x,e[t+1]=this.y,e}fromBufferAttribute(e,t){return this.x=e.getX(t),this.y=e.getY(t),this}rotateAround(e,t){let n=Math.cos(t),s=Math.sin(t),r=this.x-e.x,o=this.y-e.y;return this.x=r*n-o*s+e.x,this.y=r*s+o*n+e.y,this}random(){return this.x=Math.random(),this.y=Math.random(),this}*[Symbol.iterator](){yield this.x,yield this.y}},ui=class{constructor(e=0,t=0,n=0,s=1){this.isQuaternion=!0,this._x=e,this._y=t,this._z=n,this._w=s}static slerpFlat(e,t,n,s,r,o,a){let l=n[s+0],c=n[s+1],h=n[s+2],d=n[s+3],u=r[o+0],f=r[o+1],g=r[o+2],x=r[o+3];if(d!==x||l!==u||c!==f||h!==g){let m=l*u+c*f+h*g+d*x;m<0&&(u=-u,f=-f,g=-g,x=-x,m=-m);let p=1-a;if(m<.9995){let y=Math.acos(m),E=Math.sin(y);p=Math.sin(p*y)/E,a=Math.sin(a*y)/E,l=l*p+u*a,c=c*p+f*a,h=h*p+g*a,d=d*p+x*a}else{l=l*p+u*a,c=c*p+f*a,h=h*p+g*a,d=d*p+x*a;let y=1/Math.sqrt(l*l+c*c+h*h+d*d);l*=y,c*=y,h*=y,d*=y}}e[t]=l,e[t+1]=c,e[t+2]=h,e[t+3]=d}static multiplyQuaternionsFlat(e,t,n,s,r,o){let a=n[s],l=n[s+1],c=n[s+2],h=n[s+3],d=r[o],u=r[o+1],f=r[o+2],g=r[o+3];return e[t]=a*g+h*d+l*f-c*u,e[t+1]=l*g+h*u+c*d-a*f,e[t+2]=c*g+h*f+a*u-l*d,e[t+3]=h*g-a*d-l*u-c*f,e}get x(){return this._x}set x(e){this._x=e,this._onChangeCallback()}get y(){return this._y}set y(e){this._y=e,this._onChangeCallback()}get z(){return this._z}set z(e){this._z=e,this._onChangeCallback()}get w(){return this._w}set w(e){this._w=e,this._onChangeCallback()}set(e,t,n,s){return this._x=e,this._y=t,this._z=n,this._w=s,this._onChangeCallback(),this}clone(){return new this.constructor(this._x,this._y,this._z,this._w)}copy(e){return this._x=e.x,this._y=e.y,this._z=e.z,this._w=e.w,this._onChangeCallback(),this}setFromEuler(e,t=!0){let n=e._x,s=e._y,r=e._z,o=e._order,a=Math.cos,l=Math.sin,c=a(n/2),h=a(s/2),d=a(r/2),u=l(n/2),f=l(s/2),g=l(r/2);switch(o){case"XYZ":this._x=u*h*d+c*f*g,this._y=c*f*d-u*h*g,this._z=c*h*g+u*f*d,this._w=c*h*d-u*f*g;break;case"YXZ":this._x=u*h*d+c*f*g,this._y=c*f*d-u*h*g,this._z=c*h*g-u*f*d,this._w=c*h*d+u*f*g;break;case"ZXY":this._x=u*h*d-c*f*g,this._y=c*f*d+u*h*g,this._z=c*h*g+u*f*d,this._w=c*h*d-u*f*g;break;case"ZYX":this._x=u*h*d-c*f*g,this._y=c*f*d+u*h*g,this._z=c*h*g-u*f*d,this._w=c*h*d+u*f*g;break;case"YZX":this._x=u*h*d+c*f*g,this._y=c*f*d+u*h*g,this._z=c*h*g-u*f*d,this._w=c*h*d-u*f*g;break;case"XZY":this._x=u*h*d-c*f*g,this._y=c*f*d-u*h*g,this._z=c*h*g+u*f*d,this._w=c*h*d+u*f*g;break;default:Ue("Quaternion: .setFromEuler() encountered an unknown order: "+o)}return t===!0&&this._onChangeCallback(),this}setFromAxisAngle(e,t){let n=t/2,s=Math.sin(n);return this._x=e.x*s,this._y=e.y*s,this._z=e.z*s,this._w=Math.cos(n),this._onChangeCallback(),this}setFromRotationMatrix(e){let t=e.elements,n=t[0],s=t[4],r=t[8],o=t[1],a=t[5],l=t[9],c=t[2],h=t[6],d=t[10],u=n+a+d;if(u>0){let f=.5/Math.sqrt(u+1);this._w=.25/f,this._x=(h-l)*f,this._y=(r-c)*f,this._z=(o-s)*f}else if(n>a&&n>d){let f=2*Math.sqrt(1+n-a-d);this._w=(h-l)/f,this._x=.25*f,this._y=(s+o)/f,this._z=(r+c)/f}else if(a>d){let f=2*Math.sqrt(1+a-n-d);this._w=(r-c)/f,this._x=(s+o)/f,this._y=.25*f,this._z=(l+h)/f}else{let f=2*Math.sqrt(1+d-n-a);this._w=(o-s)/f,this._x=(r+c)/f,this._y=(l+h)/f,this._z=.25*f}return this._onChangeCallback(),this}setFromUnitVectors(e,t){let n=e.dot(t)+1;return n<1e-8?(n=0,Math.abs(e.x)>Math.abs(e.z)?(this._x=-e.y,this._y=e.x,this._z=0,this._w=n):(this._x=0,this._y=-e.z,this._z=e.y,this._w=n)):(this._x=e.y*t.z-e.z*t.y,this._y=e.z*t.x-e.x*t.z,this._z=e.x*t.y-e.y*t.x,this._w=n),this.normalize()}angleTo(e){return 2*Math.acos(Math.abs(Ze(this.dot(e),-1,1)))}rotateTowards(e,t){let n=this.angleTo(e);if(n===0)return this;let s=Math.min(1,t/n);return this.slerp(e,s),this}identity(){return this.set(0,0,0,1)}invert(){return this.conjugate()}conjugate(){return this._x*=-1,this._y*=-1,this._z*=-1,this._onChangeCallback(),this}dot(e){return this._x*e._x+this._y*e._y+this._z*e._z+this._w*e._w}lengthSq(){return this._x*this._x+this._y*this._y+this._z*this._z+this._w*this._w}length(){return Math.sqrt(this._x*this._x+this._y*this._y+this._z*this._z+this._w*this._w)}normalize(){let e=this.length();return e===0?(this._x=0,this._y=0,this._z=0,this._w=1):(e=1/e,this._x=this._x*e,this._y=this._y*e,this._z=this._z*e,this._w=this._w*e),this._onChangeCallback(),this}multiply(e){return this.multiplyQuaternions(this,e)}premultiply(e){return this.multiplyQuaternions(e,this)}multiplyQuaternions(e,t){let n=e._x,s=e._y,r=e._z,o=e._w,a=t._x,l=t._y,c=t._z,h=t._w;return this._x=n*h+o*a+s*c-r*l,this._y=s*h+o*l+r*a-n*c,this._z=r*h+o*c+n*l-s*a,this._w=o*h-n*a-s*l-r*c,this._onChangeCallback(),this}slerp(e,t){let n=e._x,s=e._y,r=e._z,o=e._w,a=this.dot(e);a<0&&(n=-n,s=-s,r=-r,o=-o,a=-a);let l=1-t;if(a<.9995){let c=Math.acos(a),h=Math.sin(c);l=Math.sin(l*c)/h,t=Math.sin(t*c)/h,this._x=this._x*l+n*t,this._y=this._y*l+s*t,this._z=this._z*l+r*t,this._w=this._w*l+o*t,this._onChangeCallback()}else this._x=this._x*l+n*t,this._y=this._y*l+s*t,this._z=this._z*l+r*t,this._w=this._w*l+o*t,this.normalize();return this}slerpQuaternions(e,t,n){return this.copy(e).slerp(t,n)}random(){let e=2*Math.PI*Math.random(),t=2*Math.PI*Math.random(),n=Math.random(),s=Math.sqrt(1-n),r=Math.sqrt(n);return this.set(s*Math.sin(e),s*Math.cos(e),r*Math.sin(t),r*Math.cos(t))}equals(e){return e._x===this._x&&e._y===this._y&&e._z===this._z&&e._w===this._w}fromArray(e,t=0){return this._x=e[t],this._y=e[t+1],this._z=e[t+2],this._w=e[t+3],this._onChangeCallback(),this}toArray(e=[],t=0){return e[t]=this._x,e[t+1]=this._y,e[t+2]=this._z,e[t+3]=this._w,e}fromBufferAttribute(e,t){return this._x=e.getX(t),this._y=e.getY(t),this._z=e.getZ(t),this._w=e.getW(t),this._onChangeCallback(),this}toJSON(){return this.toArray()}_onChange(e){return this._onChangeCallback=e,this}_onChangeCallback(){}*[Symbol.iterator](){yield this._x,yield this._y,yield this._z,yield this._w}},P=class{static{this.prototype.isVector3=!0}constructor(e=0,t=0,n=0){this.x=e,this.y=t,this.z=n}set(e,t,n){return n===void 0&&(n=this.z),this.x=e,this.y=t,this.z=n,this}setScalar(e){return this.x=e,this.y=e,this.z=e,this}setX(e){return this.x=e,this}setY(e){return this.y=e,this}setZ(e){return this.z=e,this}setComponent(e,t){switch(e){case 0:this.x=t;break;case 1:this.y=t;break;case 2:this.z=t;break;default:throw new Error("THREE.Vector3: index is out of range: "+e)}return this}getComponent(e){switch(e){case 0:return this.x;case 1:return this.y;case 2:return this.z;default:throw new Error("THREE.Vector3: index is out of range: "+e)}}clone(){return new this.constructor(this.x,this.y,this.z)}copy(e){return this.x=e.x,this.y=e.y,this.z=e.z,this}add(e){return this.x+=e.x,this.y+=e.y,this.z+=e.z,this}addScalar(e){return this.x+=e,this.y+=e,this.z+=e,this}addVectors(e,t){return this.x=e.x+t.x,this.y=e.y+t.y,this.z=e.z+t.z,this}addScaledVector(e,t){return this.x+=e.x*t,this.y+=e.y*t,this.z+=e.z*t,this}sub(e){return this.x-=e.x,this.y-=e.y,this.z-=e.z,this}subScalar(e){return this.x-=e,this.y-=e,this.z-=e,this}subVectors(e,t){return this.x=e.x-t.x,this.y=e.y-t.y,this.z=e.z-t.z,this}multiply(e){return this.x*=e.x,this.y*=e.y,this.z*=e.z,this}multiplyScalar(e){return this.x*=e,this.y*=e,this.z*=e,this}multiplyVectors(e,t){return this.x=e.x*t.x,this.y=e.y*t.y,this.z=e.z*t.z,this}applyEuler(e){return this.applyQuaternion(jh.setFromEuler(e))}applyAxisAngle(e,t){return this.applyQuaternion(jh.setFromAxisAngle(e,t))}applyMatrix3(e){let t=this.x,n=this.y,s=this.z,r=e.elements;return this.x=r[0]*t+r[3]*n+r[6]*s,this.y=r[1]*t+r[4]*n+r[7]*s,this.z=r[2]*t+r[5]*n+r[8]*s,this}applyNormalMatrix(e){return this.applyMatrix3(e).normalize()}applyMatrix4(e){let t=this.x,n=this.y,s=this.z,r=e.elements,o=1/(r[3]*t+r[7]*n+r[11]*s+r[15]);return this.x=(r[0]*t+r[4]*n+r[8]*s+r[12])*o,this.y=(r[1]*t+r[5]*n+r[9]*s+r[13])*o,this.z=(r[2]*t+r[6]*n+r[10]*s+r[14])*o,this}applyQuaternion(e){let t=this.x,n=this.y,s=this.z,r=e.x,o=e.y,a=e.z,l=e.w,c=2*(o*s-a*n),h=2*(a*t-r*s),d=2*(r*n-o*t);return this.x=t+l*c+o*d-a*h,this.y=n+l*h+a*c-r*d,this.z=s+l*d+r*h-o*c,this}project(e){return this.applyMatrix4(e.matrixWorldInverse).applyMatrix4(e.projectionMatrix)}unproject(e){return this.applyMatrix4(e.projectionMatrixInverse).applyMatrix4(e.matrixWorld)}transformDirection(e){let t=this.x,n=this.y,s=this.z,r=e.elements;return this.x=r[0]*t+r[4]*n+r[8]*s,this.y=r[1]*t+r[5]*n+r[9]*s,this.z=r[2]*t+r[6]*n+r[10]*s,this.normalize()}divide(e){return this.x/=e.x,this.y/=e.y,this.z/=e.z,this}divideScalar(e){return this.multiplyScalar(1/e)}min(e){return this.x=Math.min(this.x,e.x),this.y=Math.min(this.y,e.y),this.z=Math.min(this.z,e.z),this}max(e){return this.x=Math.max(this.x,e.x),this.y=Math.max(this.y,e.y),this.z=Math.max(this.z,e.z),this}clamp(e,t){return this.x=Ze(this.x,e.x,t.x),this.y=Ze(this.y,e.y,t.y),this.z=Ze(this.z,e.z,t.z),this}clampScalar(e,t){return this.x=Ze(this.x,e,t),this.y=Ze(this.y,e,t),this.z=Ze(this.z,e,t),this}clampLength(e,t){let n=this.length();return this.divideScalar(n||1).multiplyScalar(Ze(n,e,t))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this.z=Math.floor(this.z),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this.z=Math.ceil(this.z),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this.z=Math.round(this.z),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this.z=Math.trunc(this.z),this}negate(){return this.x=-this.x,this.y=-this.y,this.z=-this.z,this}dot(e){return this.x*e.x+this.y*e.y+this.z*e.z}lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z}length(){return Math.sqrt(this.x*this.x+this.y*this.y+this.z*this.z)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)+Math.abs(this.z)}normalize(){return this.divideScalar(this.length()||1)}setLength(e){return this.normalize().multiplyScalar(e)}lerp(e,t){return this.x+=(e.x-this.x)*t,this.y+=(e.y-this.y)*t,this.z+=(e.z-this.z)*t,this}lerpVectors(e,t,n){return this.x=e.x+(t.x-e.x)*n,this.y=e.y+(t.y-e.y)*n,this.z=e.z+(t.z-e.z)*n,this}cross(e){return this.crossVectors(this,e)}crossVectors(e,t){let n=e.x,s=e.y,r=e.z,o=t.x,a=t.y,l=t.z;return this.x=s*l-r*a,this.y=r*o-n*l,this.z=n*a-s*o,this}projectOnVector(e){let t=e.lengthSq();if(t===0)return this.set(0,0,0);let n=e.dot(this)/t;return this.copy(e).multiplyScalar(n)}projectOnPlane(e){return wl.copy(this).projectOnVector(e),this.sub(wl)}reflect(e){return this.sub(wl.copy(e).multiplyScalar(2*this.dot(e)))}angleTo(e){let t=Math.sqrt(this.lengthSq()*e.lengthSq());if(t===0)return Math.PI/2;let n=this.dot(e)/t;return Math.acos(Ze(n,-1,1))}distanceTo(e){return Math.sqrt(this.distanceToSquared(e))}distanceToSquared(e){let t=this.x-e.x,n=this.y-e.y,s=this.z-e.z;return t*t+n*n+s*s}manhattanDistanceTo(e){return Math.abs(this.x-e.x)+Math.abs(this.y-e.y)+Math.abs(this.z-e.z)}setFromSpherical(e){return this.setFromSphericalCoords(e.radius,e.phi,e.theta)}setFromSphericalCoords(e,t,n){let s=Math.sin(t)*e;return this.x=s*Math.sin(n),this.y=Math.cos(t)*e,this.z=s*Math.cos(n),this}setFromCylindrical(e){return this.setFromCylindricalCoords(e.radius,e.theta,e.y)}setFromCylindricalCoords(e,t,n){return this.x=e*Math.sin(t),this.y=n,this.z=e*Math.cos(t),this}setFromMatrixPosition(e){let t=e.elements;return this.x=t[12],this.y=t[13],this.z=t[14],this}setFromMatrixScale(e){let t=this.setFromMatrixColumn(e,0).length(),n=this.setFromMatrixColumn(e,1).length(),s=this.setFromMatrixColumn(e,2).length();return this.x=t,this.y=n,this.z=s,this}setFromMatrixColumn(e,t){return this.fromArray(e.elements,t*4)}setFromMatrix3Column(e,t){return this.fromArray(e.elements,t*3)}setFromEuler(e){return this.x=e._x,this.y=e._y,this.z=e._z,this}setFromColor(e){return this.x=e.r,this.y=e.g,this.z=e.b,this}equals(e){return e.x===this.x&&e.y===this.y&&e.z===this.z}fromArray(e,t=0){return this.x=e[t],this.y=e[t+1],this.z=e[t+2],this}toArray(e=[],t=0){return e[t]=this.x,e[t+1]=this.y,e[t+2]=this.z,e}fromBufferAttribute(e,t){return this.x=e.getX(t),this.y=e.getY(t),this.z=e.getZ(t),this}random(){return this.x=Math.random(),this.y=Math.random(),this.z=Math.random(),this}randomDirection(){let e=Math.random()*Math.PI*2,t=Math.random()*2-1,n=Math.sqrt(1-t*t);return this.x=n*Math.cos(e),this.y=t,this.z=n*Math.sin(e),this}*[Symbol.iterator](){yield this.x,yield this.y,yield this.z}},wl=new P,jh=new ui,ze=class{static{this.prototype.isMatrix3=!0}constructor(e,t,n,s,r,o,a,l,c){this.elements=[1,0,0,0,1,0,0,0,1],e!==void 0&&this.set(e,t,n,s,r,o,a,l,c)}set(e,t,n,s,r,o,a,l,c){let h=this.elements;return h[0]=e,h[1]=s,h[2]=a,h[3]=t,h[4]=r,h[5]=l,h[6]=n,h[7]=o,h[8]=c,this}identity(){return this.set(1,0,0,0,1,0,0,0,1),this}copy(e){let t=this.elements,n=e.elements;return t[0]=n[0],t[1]=n[1],t[2]=n[2],t[3]=n[3],t[4]=n[4],t[5]=n[5],t[6]=n[6],t[7]=n[7],t[8]=n[8],this}extractBasis(e,t,n){return e.setFromMatrix3Column(this,0),t.setFromMatrix3Column(this,1),n.setFromMatrix3Column(this,2),this}setFromMatrix4(e){let t=e.elements;return this.set(t[0],t[4],t[8],t[1],t[5],t[9],t[2],t[6],t[10]),this}multiply(e){return this.multiplyMatrices(this,e)}premultiply(e){return this.multiplyMatrices(e,this)}multiplyMatrices(e,t){let n=e.elements,s=t.elements,r=this.elements,o=n[0],a=n[3],l=n[6],c=n[1],h=n[4],d=n[7],u=n[2],f=n[5],g=n[8],x=s[0],m=s[3],p=s[6],y=s[1],E=s[4],_=s[7],T=s[2],w=s[5],v=s[8];return r[0]=o*x+a*y+l*T,r[3]=o*m+a*E+l*w,r[6]=o*p+a*_+l*v,r[1]=c*x+h*y+d*T,r[4]=c*m+h*E+d*w,r[7]=c*p+h*_+d*v,r[2]=u*x+f*y+g*T,r[5]=u*m+f*E+g*w,r[8]=u*p+f*_+g*v,this}multiplyScalar(e){let t=this.elements;return t[0]*=e,t[3]*=e,t[6]*=e,t[1]*=e,t[4]*=e,t[7]*=e,t[2]*=e,t[5]*=e,t[8]*=e,this}determinant(){let e=this.elements,t=e[0],n=e[1],s=e[2],r=e[3],o=e[4],a=e[5],l=e[6],c=e[7],h=e[8];return t*o*h-t*a*c-n*r*h+n*a*l+s*r*c-s*o*l}invert(){let e=this.elements,t=e[0],n=e[1],s=e[2],r=e[3],o=e[4],a=e[5],l=e[6],c=e[7],h=e[8],d=h*o-a*c,u=a*l-h*r,f=c*r-o*l,g=t*d+n*u+s*f;if(g===0)return this.set(0,0,0,0,0,0,0,0,0);let x=1/g;return e[0]=d*x,e[1]=(s*c-h*n)*x,e[2]=(a*n-s*o)*x,e[3]=u*x,e[4]=(h*t-s*l)*x,e[5]=(s*r-a*t)*x,e[6]=f*x,e[7]=(n*l-c*t)*x,e[8]=(o*t-n*r)*x,this}transpose(){let e,t=this.elements;return e=t[1],t[1]=t[3],t[3]=e,e=t[2],t[2]=t[6],t[6]=e,e=t[5],t[5]=t[7],t[7]=e,this}getNormalMatrix(e){return this.setFromMatrix4(e).invert().transpose()}transposeIntoArray(e){let t=this.elements;return e[0]=t[0],e[1]=t[3],e[2]=t[6],e[3]=t[1],e[4]=t[4],e[5]=t[7],e[6]=t[2],e[7]=t[5],e[8]=t[8],this}setUvTransform(e,t,n,s,r,o,a){let l=Math.cos(r),c=Math.sin(r);return this.set(n*l,n*c,-n*(l*o+c*a)+o+e,-s*c,s*l,-s*(-c*o+l*a)+a+t,0,0,1),this}scale(e,t){return pr("Matrix3: .scale() is deprecated. Use .makeScale() instead."),this.premultiply(Tl.makeScale(e,t)),this}rotate(e){return pr("Matrix3: .rotate() is deprecated. Use .makeRotation() instead."),this.premultiply(Tl.makeRotation(-e)),this}translate(e,t){return pr("Matrix3: .translate() is deprecated. Use .makeTranslation() instead."),this.premultiply(Tl.makeTranslation(e,t)),this}makeTranslation(e,t){return e.isVector2?this.set(1,0,e.x,0,1,e.y,0,0,1):this.set(1,0,e,0,1,t,0,0,1),this}makeRotation(e){let t=Math.cos(e),n=Math.sin(e);return this.set(t,-n,0,n,t,0,0,0,1),this}makeScale(e,t){return this.set(e,0,0,0,t,0,0,0,1),this}equals(e){let t=this.elements,n=e.elements;for(let s=0;s<9;s++)if(t[s]!==n[s])return!1;return!0}fromArray(e,t=0){for(let n=0;n<9;n++)this.elements[n]=e[n+t];return this}toArray(e=[],t=0){let n=this.elements;return e[t]=n[0],e[t+1]=n[1],e[t+2]=n[2],e[t+3]=n[3],e[t+4]=n[4],e[t+5]=n[5],e[t+6]=n[6],e[t+7]=n[7],e[t+8]=n[8],e}clone(){return new this.constructor().fromArray(this.elements)}},Tl=new ze,$h=new ze().set(.4123908,.3575843,.1804808,.212639,.7151687,.0721923,.0193308,.1191948,.9505322),Jh=new ze().set(3.2409699,-1.5373832,-.4986108,-.9692436,1.8759675,.0415551,.0556301,-.203977,1.0569715);function e0(){let i={enabled:!0,workingColorSpace:gr,spaces:{},convert:function(s,r,o){return this.enabled===!1||r===o||!r||!o||(this.spaces[r].transfer===st&&(s.r=ln(s.r),s.g=ln(s.g),s.b=ln(s.b)),this.spaces[r].primaries!==this.spaces[o].primaries&&(s.applyMatrix3(this.spaces[r].toXYZ),s.applyMatrix3(this.spaces[o].fromXYZ)),this.spaces[o].transfer===st&&(s.r=Rs(s.r),s.g=Rs(s.g),s.b=Rs(s.b))),s},workingToColorSpace:function(s,r){return this.convert(s,this.workingColorSpace,r)},colorSpaceToWorking:function(s,r){return this.convert(s,r,this.workingColorSpace)},getPrimaries:function(s){return this.spaces[s].primaries},getTransfer:function(s){return s===fi?vr:this.spaces[s].transfer},getToneMappingMode:function(s){return this.spaces[s].outputColorSpaceConfig.toneMappingMode||"standard"},getLuminanceCoefficients:function(s,r=this.workingColorSpace){return s.fromArray(this.spaces[r].luminanceCoefficients)},define:function(s){Object.assign(this.spaces,s)},_getMatrix:function(s,r,o){return s.copy(this.spaces[o].fromXYZ).multiply(this.spaces[r].toXYZ)},_getDrawingBufferColorSpace:function(s){return this.spaces[s].outputColorSpaceConfig.drawingBufferColorSpace},_getUnpackColorSpace:function(s=this.workingColorSpace){return this.spaces[s].workingColorSpaceConfig.unpackColorSpace}},e=[.64,.33,.3,.6,.15,.06],t=[.2126,.7152,.0722],n=[.3127,.329];return i.define({[gr]:{primaries:e,whitePoint:n,transfer:vr,toXYZ:$h,fromXYZ:Jh,luminanceCoefficients:t,workingColorSpaceConfig:{unpackColorSpace:ci},outputColorSpaceConfig:{drawingBufferColorSpace:ci}},[ci]:{primaries:e,whitePoint:n,transfer:st,toXYZ:$h,fromXYZ:Jh,luminanceCoefficients:t,outputColorSpaceConfig:{drawingBufferColorSpace:ci}}}),i}var Ye=e0();function ln(i){return i<.04045?i*.0773993808:Math.pow(i*.9478672986+.0521327014,2.4)}function Rs(i){return i<.0031308?i*12.92:1.055*Math.pow(i,.41666)-.055}var ms,ks=class{static getDataURL(e,t="image/png"){if(/^data:/i.test(e.src)||typeof HTMLCanvasElement>"u")return e.src;let n;if(e instanceof HTMLCanvasElement)n=e;else{ms===void 0&&(ms=xr("canvas")),ms.width=e.width,ms.height=e.height;let s=ms.getContext("2d");e instanceof ImageData?s.putImageData(e,0,0):s.drawImage(e,0,0,e.width,e.height),n=ms}return n.toDataURL(t)}static sRGBToLinear(e){if(typeof HTMLImageElement<"u"&&e instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&e instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&e instanceof ImageBitmap){let t=xr("canvas");t.width=e.width,t.height=e.height;let n=t.getContext("2d");n.drawImage(e,0,0,e.width,e.height);let s=n.getImageData(0,0,e.width,e.height),r=s.data;for(let o=0;o<r.length;o++)r[o]=ln(r[o]/255)*255;return n.putImageData(s,0,0),t}else if(e.data){let t=e.data.slice(0);for(let n=0;n<t.length;n++)t instanceof Uint8Array||t instanceof Uint8ClampedArray?t[n]=Math.floor(ln(t[n]/255)*255):t[n]=ln(t[n]);return{data:t,width:e.width,height:e.height}}else return Ue("ImageUtils.sRGBToLinear(): Unsupported image type. No color space conversion applied."),e}},t0=0,hn=class{constructor(e=null){this.isTextureSource=!0,Object.defineProperty(this,"id",{value:t0++}),this.uuid=Js(),this.data=e,this.dataReady=!0,this.version=0}getSize(e){let t=this.data;return typeof HTMLVideoElement<"u"&&t instanceof HTMLVideoElement?e.set(t.videoWidth,t.videoHeight,0):typeof VideoFrame<"u"&&t instanceof VideoFrame?e.set(t.displayWidth,t.displayHeight,0):t!==null?e.set(t.width||0,t.height||0,t.depth||0):e.set(0,0,0),e}set needsUpdate(e){e===!0&&this.version++}toJSON(e){let t=e===void 0||typeof e=="string";if(!t&&e.images[this.uuid]!==void 0)return e.images[this.uuid];let n={uuid:this.uuid,url:""},s=this.data;if(s!==null){let r;if(Array.isArray(s)){r=[];for(let o=0,a=s.length;o<a;o++)s[o].isDataTexture?r.push(El(s[o].image)):r.push(El(s[o]))}else r=El(s);n.url=r}return t||(e.images[this.uuid]=n),n}};function El(i){return typeof HTMLImageElement<"u"&&i instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&i instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&i instanceof ImageBitmap?ks.getDataURL(i):i.data?{data:Array.from(i.data),width:i.width,height:i.height,type:i.data.constructor.name}:(Ue("Texture: Unable to serialize Texture."),{})}var i0=0,Al=new P,Gt=class i extends Hi{constructor(e=i.DEFAULT_IMAGE,t=i.DEFAULT_MAPPING,n=vi,s=vi,r=_t,o=di,a=Ci,l=ii,c=i.DEFAULT_ANISOTROPY,h=fi){super(),this.isTexture=!0,Object.defineProperty(this,"id",{value:i0++}),this.uuid=Js(),this.name="",this.source=new hn(e),this.mipmaps=[],this.mapping=t,this.channel=0,this.wrapS=n,this.wrapT=s,this.magFilter=r,this.minFilter=o,this.anisotropy=c,this.format=a,this.internalFormat=null,this.type=l,this.offset=new oe(0,0),this.repeat=new oe(1,1),this.center=new oe(0,0),this.rotation=0,this.matrixAutoUpdate=!0,this.matrix=new ze,this.generateMipmaps=!0,this.mipmapsAutoUpdate=!0,this.premultiplyAlpha=!1,this.flipY=!0,this.unpackAlignment=4,this.colorSpace=h,this.userData={},this.updateRanges=[],this.version=0,this.onUpdate=null,this.renderTarget=null,this.isRenderTargetTexture=!1,this.isArrayTexture=!!(e&&e.depth&&e.depth>1),this.pmremVersion=0,this.isPMREMTexture=!1,this.normalized=!1}get width(){return this.source.getSize(Al).x}get height(){return this.source.getSize(Al).y}get depth(){return this.source.getSize(Al).z}get image(){return this.source.data}set image(e){this.source.data=e}updateMatrix(){this.matrix.setUvTransform(this.offset.x,this.offset.y,this.repeat.x,this.repeat.y,this.rotation,this.center.x,this.center.y)}addUpdateRange(e,t){this.updateRanges.push({start:e,count:t})}clearUpdateRanges(){this.updateRanges.length=0}clone(){return new this.constructor().copy(this)}copy(e){return this.name=e.name,this.source=e.source,this.mipmaps=e.mipmaps.slice(0),this.mapping=e.mapping,this.channel=e.channel,this.wrapS=e.wrapS,this.wrapT=e.wrapT,this.magFilter=e.magFilter,this.minFilter=e.minFilter,this.anisotropy=e.anisotropy,this.format=e.format,this.internalFormat=e.internalFormat,this.type=e.type,this.normalized=e.normalized,this.offset.copy(e.offset),this.repeat.copy(e.repeat),this.center.copy(e.center),this.rotation=e.rotation,this.matrixAutoUpdate=e.matrixAutoUpdate,this.matrix.copy(e.matrix),this.generateMipmaps=e.generateMipmaps,this.mipmapsAutoUpdate=e.mipmapsAutoUpdate,this.premultiplyAlpha=e.premultiplyAlpha,this.flipY=e.flipY,this.unpackAlignment=e.unpackAlignment,this.colorSpace=e.colorSpace,this.renderTarget=e.renderTarget,this.isRenderTargetTexture=e.isRenderTargetTexture,this.isPMREMTexture=e.isPMREMTexture,this.isArrayTexture=e.isArrayTexture,this.userData=JSON.parse(JSON.stringify(e.userData)),this.needsUpdate=!0,this}setValues(e){for(let t in e){let n=e[t];if(n===void 0){Ue(`Texture.setValues(): parameter '${t}' has value of undefined.`);continue}let s=this[t];if(s===void 0){Ue(`Texture.setValues(): property '${t}' does not exist.`);continue}s&&n&&s.isVector2&&n.isVector2||s&&n&&s.isVector3&&n.isVector3||s&&n&&s.isMatrix3&&n.isMatrix3?s.copy(n):this[t]=n}}toJSON(e){let t=e===void 0||typeof e=="string";if(!t&&e.textures[this.uuid]!==void 0)return e.textures[this.uuid];let n={metadata:{version:4.7,type:"Texture",generator:"Texture.toJSON"},uuid:this.uuid,name:this.name,image:this.source.toJSON(e).uuid,mapping:this.mapping,channel:this.channel,repeat:[this.repeat.x,this.repeat.y],offset:[this.offset.x,this.offset.y],center:[this.center.x,this.center.y],rotation:this.rotation,wrap:[this.wrapS,this.wrapT],format:this.format,internalFormat:this.internalFormat,type:this.type,normalized:this.normalized,colorSpace:this.colorSpace,minFilter:this.minFilter,magFilter:this.magFilter,anisotropy:this.anisotropy,flipY:this.flipY,generateMipmaps:this.generateMipmaps,mipmapsAutoUpdate:this.mipmapsAutoUpdate,premultiplyAlpha:this.premultiplyAlpha,unpackAlignment:this.unpackAlignment};return Object.keys(this.userData).length>0&&(n.userData=this.userData),t||(e.textures[this.uuid]=n),n}dispose(){this.dispatchEvent({type:"dispose"})}transformUv(e){if(this.mapping!==lc)return e;if(e.applyMatrix3(this.matrix),e.x<0||e.x>1)switch(this.wrapS){case Is:e.x=e.x-Math.floor(e.x);break;case vi:e.x=e.x<0?0:1;break;case Ds:Math.abs(Math.floor(e.x)%2)===1?e.x=Math.ceil(e.x)-e.x:e.x=e.x-Math.floor(e.x);break}if(e.y<0||e.y>1)switch(this.wrapT){case Is:e.y=e.y-Math.floor(e.y);break;case vi:e.y=e.y<0?0:1;break;case Ds:Math.abs(Math.floor(e.y)%2)===1?e.y=Math.ceil(e.y)-e.y:e.y=e.y-Math.floor(e.y);break}return this.flipY&&(e.y=1-e.y),e}set needsUpdate(e){e===!0&&(this.version++,this.source.needsUpdate=!0)}set needsPMREMUpdate(e){e===!0&&this.pmremVersion++}};Gt.DEFAULT_IMAGE=null;Gt.DEFAULT_MAPPING=lc;Gt.DEFAULT_ANISOTROPY=1;var vt=class{static{this.prototype.isVector4=!0}constructor(e=0,t=0,n=0,s=1){this.x=e,this.y=t,this.z=n,this.w=s}get width(){return this.z}set width(e){this.z=e}get height(){return this.w}set height(e){this.w=e}set(e,t,n,s){return this.x=e,this.y=t,this.z=n,this.w=s,this}setScalar(e){return this.x=e,this.y=e,this.z=e,this.w=e,this}setX(e){return this.x=e,this}setY(e){return this.y=e,this}setZ(e){return this.z=e,this}setW(e){return this.w=e,this}setComponent(e,t){switch(e){case 0:this.x=t;break;case 1:this.y=t;break;case 2:this.z=t;break;case 3:this.w=t;break;default:throw new Error("THREE.Vector4: index is out of range: "+e)}return this}getComponent(e){switch(e){case 0:return this.x;case 1:return this.y;case 2:return this.z;case 3:return this.w;default:throw new Error("THREE.Vector4: index is out of range: "+e)}}clone(){return new this.constructor(this.x,this.y,this.z,this.w)}copy(e){return this.x=e.x,this.y=e.y,this.z=e.z,this.w=e.w!==void 0?e.w:1,this}add(e){return this.x+=e.x,this.y+=e.y,this.z+=e.z,this.w+=e.w,this}addScalar(e){return this.x+=e,this.y+=e,this.z+=e,this.w+=e,this}addVectors(e,t){return this.x=e.x+t.x,this.y=e.y+t.y,this.z=e.z+t.z,this.w=e.w+t.w,this}addScaledVector(e,t){return this.x+=e.x*t,this.y+=e.y*t,this.z+=e.z*t,this.w+=e.w*t,this}sub(e){return this.x-=e.x,this.y-=e.y,this.z-=e.z,this.w-=e.w,this}subScalar(e){return this.x-=e,this.y-=e,this.z-=e,this.w-=e,this}subVectors(e,t){return this.x=e.x-t.x,this.y=e.y-t.y,this.z=e.z-t.z,this.w=e.w-t.w,this}multiply(e){return this.x*=e.x,this.y*=e.y,this.z*=e.z,this.w*=e.w,this}multiplyScalar(e){return this.x*=e,this.y*=e,this.z*=e,this.w*=e,this}applyMatrix4(e){let t=this.x,n=this.y,s=this.z,r=this.w,o=e.elements;return this.x=o[0]*t+o[4]*n+o[8]*s+o[12]*r,this.y=o[1]*t+o[5]*n+o[9]*s+o[13]*r,this.z=o[2]*t+o[6]*n+o[10]*s+o[14]*r,this.w=o[3]*t+o[7]*n+o[11]*s+o[15]*r,this}divide(e){return this.x/=e.x,this.y/=e.y,this.z/=e.z,this.w/=e.w,this}divideScalar(e){return this.multiplyScalar(1/e)}setAxisAngleFromQuaternion(e){this.w=2*Math.acos(e.w);let t=Math.sqrt(1-e.w*e.w);return t<1e-4?(this.x=1,this.y=0,this.z=0):(this.x=e.x/t,this.y=e.y/t,this.z=e.z/t),this}setAxisAngleFromRotationMatrix(e){let t,n,s,r,l=e.elements,c=l[0],h=l[4],d=l[8],u=l[1],f=l[5],g=l[9],x=l[2],m=l[6],p=l[10];if(Math.abs(h-u)<.01&&Math.abs(d-x)<.01&&Math.abs(g-m)<.01){if(Math.abs(h+u)<.1&&Math.abs(d+x)<.1&&Math.abs(g+m)<.1&&Math.abs(c+f+p-3)<.1)return this.set(1,0,0,0),this;t=Math.PI;let E=(c+1)/2,_=(f+1)/2,T=(p+1)/2,w=(h+u)/4,v=(d+x)/4,S=(g+m)/4;return E>_&&E>T?E<.01?(n=0,s=.707106781,r=.707106781):(n=Math.sqrt(E),s=w/n,r=v/n):_>T?_<.01?(n=.707106781,s=0,r=.707106781):(s=Math.sqrt(_),n=w/s,r=S/s):T<.01?(n=.707106781,s=.707106781,r=0):(r=Math.sqrt(T),n=v/r,s=S/r),this.set(n,s,r,t),this}let y=Math.sqrt((m-g)*(m-g)+(d-x)*(d-x)+(u-h)*(u-h));return Math.abs(y)<.001&&(y=1),this.x=(m-g)/y,this.y=(d-x)/y,this.z=(u-h)/y,this.w=Math.acos((c+f+p-1)/2),this}setFromMatrixPosition(e){let t=e.elements;return this.x=t[12],this.y=t[13],this.z=t[14],this.w=t[15],this}min(e){return this.x=Math.min(this.x,e.x),this.y=Math.min(this.y,e.y),this.z=Math.min(this.z,e.z),this.w=Math.min(this.w,e.w),this}max(e){return this.x=Math.max(this.x,e.x),this.y=Math.max(this.y,e.y),this.z=Math.max(this.z,e.z),this.w=Math.max(this.w,e.w),this}clamp(e,t){return this.x=Ze(this.x,e.x,t.x),this.y=Ze(this.y,e.y,t.y),this.z=Ze(this.z,e.z,t.z),this.w=Ze(this.w,e.w,t.w),this}clampScalar(e,t){return this.x=Ze(this.x,e,t),this.y=Ze(this.y,e,t),this.z=Ze(this.z,e,t),this.w=Ze(this.w,e,t),this}clampLength(e,t){let n=this.length();return this.divideScalar(n||1).multiplyScalar(Ze(n,e,t))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this.z=Math.floor(this.z),this.w=Math.floor(this.w),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this.z=Math.ceil(this.z),this.w=Math.ceil(this.w),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this.z=Math.round(this.z),this.w=Math.round(this.w),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this.z=Math.trunc(this.z),this.w=Math.trunc(this.w),this}negate(){return this.x=-this.x,this.y=-this.y,this.z=-this.z,this.w=-this.w,this}dot(e){return this.x*e.x+this.y*e.y+this.z*e.z+this.w*e.w}lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z+this.w*this.w}length(){return Math.sqrt(this.x*this.x+this.y*this.y+this.z*this.z+this.w*this.w)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)+Math.abs(this.z)+Math.abs(this.w)}normalize(){return this.divideScalar(this.length()||1)}setLength(e){return this.normalize().multiplyScalar(e)}lerp(e,t){return this.x+=(e.x-this.x)*t,this.y+=(e.y-this.y)*t,this.z+=(e.z-this.z)*t,this.w+=(e.w-this.w)*t,this}lerpVectors(e,t,n){return this.x=e.x+(t.x-e.x)*n,this.y=e.y+(t.y-e.y)*n,this.z=e.z+(t.z-e.z)*n,this.w=e.w+(t.w-e.w)*n,this}equals(e){return e.x===this.x&&e.y===this.y&&e.z===this.z&&e.w===this.w}fromArray(e,t=0){return this.x=e[t],this.y=e[t+1],this.z=e[t+2],this.w=e[t+3],this}toArray(e=[],t=0){return e[t]=this.x,e[t+1]=this.y,e[t+2]=this.z,e[t+3]=this.w,e}fromBufferAttribute(e,t){return this.x=e.getX(t),this.y=e.getY(t),this.z=e.getZ(t),this.w=e.getW(t),this}random(){return this.x=Math.random(),this.y=Math.random(),this.z=Math.random(),this.w=Math.random(),this}*[Symbol.iterator](){yield this.x,yield this.y,yield this.z,yield this.w}},Xo=class extends Hi{constructor(e=1,t=1,n={}){super(),n=Object.assign({generateMipmaps:!1,internalFormat:null,minFilter:_t,depthBuffer:!0,stencilBuffer:!1,resolveColorBuffer:!0,resolveDepthBuffer:!0,resolveStencilBuffer:!0,storeMultisampledColorBuffer:!0,storeMultisampledDepthBuffer:!0,storeMultisampledStencilBuffer:!0,depthTexture:null,samples:0,count:1,depth:1,multiview:!1,useArrayDepthTexture:!1},n),this.isRenderTarget=!0,this.width=e,this.height=t,this.depth=n.depth,this.scissor=new vt(0,0,e,t),this.scissorTest=!1,this.viewport=new vt(0,0,e,t),this.textures=[];let s=n.count;for(let r=0;r<s;r++)this.textures[r]=new Gt({width:e,height:t,depth:n.depth}),this.textures[r].isRenderTargetTexture=!0,this.textures[r].renderTarget=this;this._setTextureOptions(n),this.depthBuffer=n.depthBuffer,this.stencilBuffer=n.stencilBuffer,this.resolveColorBuffer=n.resolveColorBuffer,this.resolveDepthBuffer=n.resolveDepthBuffer,this.resolveStencilBuffer=n.resolveStencilBuffer,this.storeMultisampledColorBuffer=n.storeMultisampledColorBuffer,this.storeMultisampledDepthBuffer=n.storeMultisampledDepthBuffer,this.storeMultisampledStencilBuffer=n.storeMultisampledStencilBuffer,this._depthTexture=null,this.depthTexture=n.depthTexture,this.samples=n.samples,this.multiview=n.multiview,this.useArrayDepthTexture=n.useArrayDepthTexture}_setTextureOptions(e={}){let t={minFilter:_t,generateMipmaps:!1,flipY:!1,internalFormat:null};e.mapping!==void 0&&(t.mapping=e.mapping),e.wrapS!==void 0&&(t.wrapS=e.wrapS),e.wrapT!==void 0&&(t.wrapT=e.wrapT),e.wrapR!==void 0&&(t.wrapR=e.wrapR),e.magFilter!==void 0&&(t.magFilter=e.magFilter),e.minFilter!==void 0&&(t.minFilter=e.minFilter),e.format!==void 0&&(t.format=e.format),e.type!==void 0&&(t.type=e.type),e.anisotropy!==void 0&&(t.anisotropy=e.anisotropy),e.colorSpace!==void 0&&(t.colorSpace=e.colorSpace),e.flipY!==void 0&&(t.flipY=e.flipY),e.generateMipmaps!==void 0&&(t.generateMipmaps=e.generateMipmaps),e.mipmapsAutoUpdate!==void 0&&(t.mipmapsAutoUpdate=e.mipmapsAutoUpdate),e.internalFormat!==void 0&&(t.internalFormat=e.internalFormat);for(let n=0;n<this.textures.length;n++)this.textures[n].setValues(t)}get texture(){return this.textures[0]}set texture(e){this.textures[0]=e}set depthTexture(e){this._depthTexture!==null&&this._depthTexture.renderTarget===this&&(this._depthTexture.renderTarget=null),e!==null&&e.renderTarget===null&&(e.renderTarget=this),this._depthTexture=e}get depthTexture(){return this._depthTexture}setSize(e,t,n=1){if(this.width!==e||this.height!==t||this.depth!==n){this.width=e,this.height=t,this.depth=n;for(let s=0,r=this.textures.length;s<r;s++)this.textures[s].image.width=e,this.textures[s].image.height=t,this.textures[s].image.depth=n,this.textures[s].isData3DTexture!==!0&&(this.textures[s].isArrayTexture=this.textures[s].image.depth>1);this.dispose()}this.viewport.set(0,0,e,t),this.scissor.set(0,0,e,t)}clone(){return new this.constructor().copy(this)}copy(e){this.width=e.width,this.height=e.height,this.depth=e.depth,this.scissor.copy(e.scissor),this.scissorTest=e.scissorTest,this.viewport.copy(e.viewport),this.textures.length=0;for(let t=0,n=e.textures.length;t<n;t++){this.textures[t]=e.textures[t].clone(),this.textures[t].isRenderTargetTexture=!0,this.textures[t].renderTarget=this;let s=Object.assign({},e.textures[t].image);this.textures[t].source=new hn(s)}if(this.depthBuffer=e.depthBuffer,this.stencilBuffer=e.stencilBuffer,this.resolveColorBuffer=e.resolveColorBuffer,this.resolveDepthBuffer=e.resolveDepthBuffer,this.resolveStencilBuffer=e.resolveStencilBuffer,this.storeMultisampledColorBuffer=e.storeMultisampledColorBuffer,this.storeMultisampledDepthBuffer=e.storeMultisampledDepthBuffer,this.storeMultisampledStencilBuffer=e.storeMultisampledStencilBuffer,e.depthTexture!==null)if(e.depthTexture.renderTarget===e){let t=e.depthTexture.clone();t.renderTarget=null,this.depthTexture=t}else this.depthTexture=e.depthTexture;else this.depthTexture=null;return this.samples=e.samples,this.multiview=e.multiview,this.useArrayDepthTexture=e.useArrayDepthTexture,this}dispose(){this.dispatchEvent({type:"dispose"})}},wt=class extends Xo{constructor(e=1,t=1,n={}){super(e,t,n),this.isWebGLRenderTarget=!0}},yr=class extends Gt{constructor(e=null,t=1,n=1,s=1){super(null),this.isDataArrayTexture=!0,this.image={data:e,width:t,height:n,depth:s},this.magFilter=Pt,this.minFilter=Pt,this.wrapR=vi,this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1,this.layerUpdates=new Set}copy(e){return super.copy(e),this.wrapR=e.wrapR,this}addLayerUpdate(e){this.layerUpdates.add(e)}clearLayerUpdates(){this.layerUpdates.clear()}};var qo=class extends Gt{constructor(e=null,t=1,n=1,s=1){super(null),this.isData3DTexture=!0,this.image={data:e,width:t,height:n,depth:s},this.magFilter=Pt,this.minFilter=Pt,this.wrapR=vi,this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1}copy(e){return super.copy(e),this.wrapR=e.wrapR,this}};var rt=class i{static{this.prototype.isMatrix4=!0}constructor(e,t,n,s,r,o,a,l,c,h,d,u,f,g,x,m){this.elements=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],e!==void 0&&this.set(e,t,n,s,r,o,a,l,c,h,d,u,f,g,x,m)}set(e,t,n,s,r,o,a,l,c,h,d,u,f,g,x,m){let p=this.elements;return p[0]=e,p[4]=t,p[8]=n,p[12]=s,p[1]=r,p[5]=o,p[9]=a,p[13]=l,p[2]=c,p[6]=h,p[10]=d,p[14]=u,p[3]=f,p[7]=g,p[11]=x,p[15]=m,this}identity(){return this.set(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1),this}clone(){return new i().fromArray(this.elements)}copy(e){let t=this.elements,n=e.elements;return t[0]=n[0],t[1]=n[1],t[2]=n[2],t[3]=n[3],t[4]=n[4],t[5]=n[5],t[6]=n[6],t[7]=n[7],t[8]=n[8],t[9]=n[9],t[10]=n[10],t[11]=n[11],t[12]=n[12],t[13]=n[13],t[14]=n[14],t[15]=n[15],this}copyPosition(e){let t=this.elements,n=e.elements;return t[12]=n[12],t[13]=n[13],t[14]=n[14],this}setFromMatrix3(e){let t=e.elements;return this.set(t[0],t[3],t[6],0,t[1],t[4],t[7],0,t[2],t[5],t[8],0,0,0,0,1),this}extractBasis(e,t,n){return this.determinantAffine()===0?(e.set(1,0,0),t.set(0,1,0),n.set(0,0,1),this):(e.setFromMatrixColumn(this,0),t.setFromMatrixColumn(this,1),n.setFromMatrixColumn(this,2),this)}makeBasis(e,t,n){return this.set(e.x,t.x,n.x,0,e.y,t.y,n.y,0,e.z,t.z,n.z,0,0,0,0,1),this}extractRotation(e){if(e.determinantAffine()===0)return this.identity();let t=this.elements,n=e.elements,s=1/gs.setFromMatrixColumn(e,0).length(),r=1/gs.setFromMatrixColumn(e,1).length(),o=1/gs.setFromMatrixColumn(e,2).length();return t[0]=n[0]*s,t[1]=n[1]*s,t[2]=n[2]*s,t[3]=0,t[4]=n[4]*r,t[5]=n[5]*r,t[6]=n[6]*r,t[7]=0,t[8]=n[8]*o,t[9]=n[9]*o,t[10]=n[10]*o,t[11]=0,t[12]=0,t[13]=0,t[14]=0,t[15]=1,this}makeRotationFromEuler(e){let t=this.elements,n=e.x,s=e.y,r=e.z,o=Math.cos(n),a=Math.sin(n),l=Math.cos(s),c=Math.sin(s),h=Math.cos(r),d=Math.sin(r);if(e.order==="XYZ"){let u=o*h,f=o*d,g=a*h,x=a*d;t[0]=l*h,t[4]=-l*d,t[8]=c,t[1]=f+g*c,t[5]=u-x*c,t[9]=-a*l,t[2]=x-u*c,t[6]=g+f*c,t[10]=o*l}else if(e.order==="YXZ"){let u=l*h,f=l*d,g=c*h,x=c*d;t[0]=u+x*a,t[4]=g*a-f,t[8]=o*c,t[1]=o*d,t[5]=o*h,t[9]=-a,t[2]=f*a-g,t[6]=x+u*a,t[10]=o*l}else if(e.order==="ZXY"){let u=l*h,f=l*d,g=c*h,x=c*d;t[0]=u-x*a,t[4]=-o*d,t[8]=g+f*a,t[1]=f+g*a,t[5]=o*h,t[9]=x-u*a,t[2]=-o*c,t[6]=a,t[10]=o*l}else if(e.order==="ZYX"){let u=o*h,f=o*d,g=a*h,x=a*d;t[0]=l*h,t[4]=g*c-f,t[8]=u*c+x,t[1]=l*d,t[5]=x*c+u,t[9]=f*c-g,t[2]=-c,t[6]=a*l,t[10]=o*l}else if(e.order==="YZX"){let u=o*l,f=o*c,g=a*l,x=a*c;t[0]=l*h,t[4]=x-u*d,t[8]=g*d+f,t[1]=d,t[5]=o*h,t[9]=-a*h,t[2]=-c*h,t[6]=f*d+g,t[10]=u-x*d}else if(e.order==="XZY"){let u=o*l,f=o*c,g=a*l,x=a*c;t[0]=l*h,t[4]=-d,t[8]=c*h,t[1]=u*d+x,t[5]=o*h,t[9]=f*d-g,t[2]=g*d-f,t[6]=a*h,t[10]=x*d+u}return t[3]=0,t[7]=0,t[11]=0,t[12]=0,t[13]=0,t[14]=0,t[15]=1,this}makeRotationFromQuaternion(e){return this.compose(n0,e,s0)}lookAt(e,t,n){let s=this.elements;return wi.subVectors(e,t),wi.lengthSq()===0&&(wi.z=1),wi.normalize(),Sn.crossVectors(n,wi),Sn.lengthSq()===0&&(Math.abs(n.z)===1?wi.x+=1e-4:wi.z+=1e-4,wi.normalize(),Sn.crossVectors(n,wi)),Sn.normalize(),co.crossVectors(wi,Sn),s[0]=Sn.x,s[4]=co.x,s[8]=wi.x,s[1]=Sn.y,s[5]=co.y,s[9]=wi.y,s[2]=Sn.z,s[6]=co.z,s[10]=wi.z,this}multiply(e){return this.multiplyMatrices(this,e)}premultiply(e){return this.multiplyMatrices(e,this)}multiplyMatrices(e,t){let n=e.elements,s=t.elements,r=this.elements,o=n[0],a=n[4],l=n[8],c=n[12],h=n[1],d=n[5],u=n[9],f=n[13],g=n[2],x=n[6],m=n[10],p=n[14],y=n[3],E=n[7],_=n[11],T=n[15],w=s[0],v=s[4],S=s[8],I=s[12],R=s[1],U=s[5],F=s[9],O=s[13],C=s[2],k=s[6],X=s[10],H=s[14],te=s[3],q=s[7],J=s[11],ie=s[15];return r[0]=o*w+a*R+l*C+c*te,r[4]=o*v+a*U+l*k+c*q,r[8]=o*S+a*F+l*X+c*J,r[12]=o*I+a*O+l*H+c*ie,r[1]=h*w+d*R+u*C+f*te,r[5]=h*v+d*U+u*k+f*q,r[9]=h*S+d*F+u*X+f*J,r[13]=h*I+d*O+u*H+f*ie,r[2]=g*w+x*R+m*C+p*te,r[6]=g*v+x*U+m*k+p*q,r[10]=g*S+x*F+m*X+p*J,r[14]=g*I+x*O+m*H+p*ie,r[3]=y*w+E*R+_*C+T*te,r[7]=y*v+E*U+_*k+T*q,r[11]=y*S+E*F+_*X+T*J,r[15]=y*I+E*O+_*H+T*ie,this}multiplyScalar(e){let t=this.elements;return t[0]*=e,t[4]*=e,t[8]*=e,t[12]*=e,t[1]*=e,t[5]*=e,t[9]*=e,t[13]*=e,t[2]*=e,t[6]*=e,t[10]*=e,t[14]*=e,t[3]*=e,t[7]*=e,t[11]*=e,t[15]*=e,this}determinant(){let e=this.elements,t=e[0],n=e[4],s=e[8],r=e[12],o=e[1],a=e[5],l=e[9],c=e[13],h=e[2],d=e[6],u=e[10],f=e[14],g=e[3],x=e[7],m=e[11],p=e[15],y=l*f-c*u,E=a*f-c*d,_=a*u-l*d,T=o*f-c*h,w=o*u-l*h,v=o*d-a*h;return t*(x*y-m*E+p*_)-n*(g*y-m*T+p*w)+s*(g*E-x*T+p*v)-r*(g*_-x*w+m*v)}determinantAffine(){let e=this.elements,t=e[0],n=e[4],s=e[8],r=e[1],o=e[5],a=e[9],l=e[2],c=e[6],h=e[10];return t*(o*h-a*c)-n*(r*h-a*l)+s*(r*c-o*l)}transpose(){let e=this.elements,t;return t=e[1],e[1]=e[4],e[4]=t,t=e[2],e[2]=e[8],e[8]=t,t=e[6],e[6]=e[9],e[9]=t,t=e[3],e[3]=e[12],e[12]=t,t=e[7],e[7]=e[13],e[13]=t,t=e[11],e[11]=e[14],e[14]=t,this}setPosition(e,t,n){let s=this.elements;return e.isVector3?(s[12]=e.x,s[13]=e.y,s[14]=e.z):(s[12]=e,s[13]=t,s[14]=n),this}invert(){let e=this.elements,t=e[0],n=e[1],s=e[2],r=e[3],o=e[4],a=e[5],l=e[6],c=e[7],h=e[8],d=e[9],u=e[10],f=e[11],g=e[12],x=e[13],m=e[14],p=e[15],y=t*a-n*o,E=t*l-s*o,_=t*c-r*o,T=n*l-s*a,w=n*c-r*a,v=s*c-r*l,S=h*x-d*g,I=h*m-u*g,R=h*p-f*g,U=d*m-u*x,F=d*p-f*x,O=u*p-f*m,C=y*O-E*F+_*U+T*R-w*I+v*S;if(C===0)return this.set(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0);let k=1/C;return e[0]=(a*O-l*F+c*U)*k,e[1]=(s*F-n*O-r*U)*k,e[2]=(x*v-m*w+p*T)*k,e[3]=(u*w-d*v-f*T)*k,e[4]=(l*R-o*O-c*I)*k,e[5]=(t*O-s*R+r*I)*k,e[6]=(m*_-g*v-p*E)*k,e[7]=(h*v-u*_+f*E)*k,e[8]=(o*F-a*R+c*S)*k,e[9]=(n*R-t*F-r*S)*k,e[10]=(g*w-x*_+p*y)*k,e[11]=(d*_-h*w-f*y)*k,e[12]=(a*I-o*U-l*S)*k,e[13]=(t*U-n*I+s*S)*k,e[14]=(x*E-g*T-m*y)*k,e[15]=(h*T-d*E+u*y)*k,this}scale(e){let t=this.elements,n=e.x,s=e.y,r=e.z;return t[0]*=n,t[4]*=s,t[8]*=r,t[1]*=n,t[5]*=s,t[9]*=r,t[2]*=n,t[6]*=s,t[10]*=r,t[3]*=n,t[7]*=s,t[11]*=r,this}getMaxScaleOnAxis(){let e=this.elements,t=e[0]*e[0]+e[1]*e[1]+e[2]*e[2],n=e[4]*e[4]+e[5]*e[5]+e[6]*e[6],s=e[8]*e[8]+e[9]*e[9]+e[10]*e[10];return Math.sqrt(Math.max(t,n,s))}makeTranslation(e,t,n){return e.isVector3?this.set(1,0,0,e.x,0,1,0,e.y,0,0,1,e.z,0,0,0,1):this.set(1,0,0,e,0,1,0,t,0,0,1,n,0,0,0,1),this}makeRotationX(e){let t=Math.cos(e),n=Math.sin(e);return this.set(1,0,0,0,0,t,-n,0,0,n,t,0,0,0,0,1),this}makeRotationY(e){let t=Math.cos(e),n=Math.sin(e);return this.set(t,0,n,0,0,1,0,0,-n,0,t,0,0,0,0,1),this}makeRotationZ(e){let t=Math.cos(e),n=Math.sin(e);return this.set(t,-n,0,0,n,t,0,0,0,0,1,0,0,0,0,1),this}makeRotationAxis(e,t){let n=Math.cos(t),s=Math.sin(t),r=1-n,o=e.x,a=e.y,l=e.z,c=r*o,h=r*a;return this.set(c*o+n,c*a-s*l,c*l+s*a,0,c*a+s*l,h*a+n,h*l-s*o,0,c*l-s*a,h*l+s*o,r*l*l+n,0,0,0,0,1),this}makeScale(e,t,n){return this.set(e,0,0,0,0,t,0,0,0,0,n,0,0,0,0,1),this}makeShear(e,t,n,s,r,o){return this.set(1,n,r,0,e,1,o,0,t,s,1,0,0,0,0,1),this}compose(e,t,n){let s=this.elements,r=t._x,o=t._y,a=t._z,l=t._w,c=r+r,h=o+o,d=a+a,u=r*c,f=r*h,g=r*d,x=o*h,m=o*d,p=a*d,y=l*c,E=l*h,_=l*d,T=n.x,w=n.y,v=n.z;return s[0]=(1-(x+p))*T,s[1]=(f+_)*T,s[2]=(g-E)*T,s[3]=0,s[4]=(f-_)*w,s[5]=(1-(u+p))*w,s[6]=(m+y)*w,s[7]=0,s[8]=(g+E)*v,s[9]=(m-y)*v,s[10]=(1-(u+x))*v,s[11]=0,s[12]=e.x,s[13]=e.y,s[14]=e.z,s[15]=1,this}decompose(e,t,n){let s=this.elements;e.x=s[12],e.y=s[13],e.z=s[14];let r=this.determinantAffine();if(r===0)return n.set(1,1,1),t.identity(),this;let o=gs.set(s[0],s[1],s[2]).length(),a=gs.set(s[4],s[5],s[6]).length(),l=gs.set(s[8],s[9],s[10]).length();r<0&&(o=-o),zi.copy(this);let c=1/o,h=1/a,d=1/l;return zi.elements[0]*=c,zi.elements[1]*=c,zi.elements[2]*=c,zi.elements[4]*=h,zi.elements[5]*=h,zi.elements[6]*=h,zi.elements[8]*=d,zi.elements[9]*=d,zi.elements[10]*=d,t.setFromRotationMatrix(zi),n.x=o,n.y=a,n.z=l,this}makePerspective(e,t,n,s,r,o,a=Ui,l=!1){let c=this.elements,h=2*r/(t-e),d=2*r/(n-s),u=(t+e)/(t-e),f=(n+s)/(n-s),g,x;if(l)g=r/(o-r),x=o*r/(o-r);else if(a===Ui)g=-(o+r)/(o-r),x=-2*o*r/(o-r);else if(a===Us)g=-o/(o-r),x=-o*r/(o-r);else throw new Error("THREE.Matrix4.makePerspective(): Invalid coordinate system: "+a);return c[0]=h,c[4]=0,c[8]=u,c[12]=0,c[1]=0,c[5]=d,c[9]=f,c[13]=0,c[2]=0,c[6]=0,c[10]=g,c[14]=x,c[3]=0,c[7]=0,c[11]=-1,c[15]=0,this}makeOrthographic(e,t,n,s,r,o,a=Ui,l=!1){let c=this.elements,h=2/(t-e),d=2/(n-s),u=-(t+e)/(t-e),f=-(n+s)/(n-s),g,x;if(l)g=1/(o-r),x=o/(o-r);else if(a===Ui)g=-2/(o-r),x=-(o+r)/(o-r);else if(a===Us)g=-1/(o-r),x=-r/(o-r);else throw new Error("THREE.Matrix4.makeOrthographic(): Invalid coordinate system: "+a);return c[0]=h,c[4]=0,c[8]=0,c[12]=u,c[1]=0,c[5]=d,c[9]=0,c[13]=f,c[2]=0,c[6]=0,c[10]=g,c[14]=x,c[3]=0,c[7]=0,c[11]=0,c[15]=1,this}equals(e){let t=this.elements,n=e.elements;for(let s=0;s<16;s++)if(t[s]!==n[s])return!1;return!0}fromArray(e,t=0){for(let n=0;n<16;n++)this.elements[n]=e[n+t];return this}toArray(e=[],t=0){let n=this.elements;return e[t]=n[0],e[t+1]=n[1],e[t+2]=n[2],e[t+3]=n[3],e[t+4]=n[4],e[t+5]=n[5],e[t+6]=n[6],e[t+7]=n[7],e[t+8]=n[8],e[t+9]=n[9],e[t+10]=n[10],e[t+11]=n[11],e[t+12]=n[12],e[t+13]=n[13],e[t+14]=n[14],e[t+15]=n[15],e}},gs=new P,zi=new rt,n0=new P(0,0,0),s0=new P(1,1,1),Sn=new P,co=new P,wi=new P,Qh=new rt,eu=new ui,An=class i{constructor(e=0,t=0,n=0,s=i.DEFAULT_ORDER){this.isEuler=!0,this._x=e,this._y=t,this._z=n,this._order=s}get x(){return this._x}set x(e){this._x=e,this._onChangeCallback()}get y(){return this._y}set y(e){this._y=e,this._onChangeCallback()}get z(){return this._z}set z(e){this._z=e,this._onChangeCallback()}get order(){return this._order}set order(e){this._order=e,this._onChangeCallback()}set(e,t,n,s=this._order){return this._x=e,this._y=t,this._z=n,this._order=s,this._onChangeCallback(),this}clone(){return new this.constructor(this._x,this._y,this._z,this._order)}copy(e){return this._x=e._x,this._y=e._y,this._z=e._z,this._order=e._order,this._onChangeCallback(),this}setFromRotationMatrix(e,t=this._order,n=!0){let s=e.elements,r=s[0],o=s[4],a=s[8],l=s[1],c=s[5],h=s[9],d=s[2],u=s[6],f=s[10];switch(t){case"XYZ":this._y=Math.asin(Ze(a,-1,1)),Math.abs(a)<.9999999?(this._x=Math.atan2(-h,f),this._z=Math.atan2(-o,r)):(this._x=Math.atan2(u,c),this._z=0);break;case"YXZ":this._x=Math.asin(-Ze(h,-1,1)),Math.abs(h)<.9999999?(this._y=Math.atan2(a,f),this._z=Math.atan2(l,c)):(this._y=Math.atan2(-d,r),this._z=0);break;case"ZXY":this._x=Math.asin(Ze(u,-1,1)),Math.abs(u)<.9999999?(this._y=Math.atan2(-d,f),this._z=Math.atan2(-o,c)):(this._y=0,this._z=Math.atan2(l,r));break;case"ZYX":this._y=Math.asin(-Ze(d,-1,1)),Math.abs(d)<.9999999?(this._x=Math.atan2(u,f),this._z=Math.atan2(l,r)):(this._x=0,this._z=Math.atan2(-o,c));break;case"YZX":this._z=Math.asin(Ze(l,-1,1)),Math.abs(l)<.9999999?(this._x=Math.atan2(-h,c),this._y=Math.atan2(-d,r)):(this._x=0,this._y=Math.atan2(a,f));break;case"XZY":this._z=Math.asin(-Ze(o,-1,1)),Math.abs(o)<.9999999?(this._x=Math.atan2(u,c),this._y=Math.atan2(a,r)):(this._x=Math.atan2(-h,f),this._y=0);break;default:Ue("Euler: .setFromRotationMatrix() encountered an unknown order: "+t)}return this._order=t,n===!0&&this._onChangeCallback(),this}setFromQuaternion(e,t,n){return Qh.makeRotationFromQuaternion(e),this.setFromRotationMatrix(Qh,t,n)}setFromVector3(e,t=this._order){return this.set(e.x,e.y,e.z,t)}reorder(e){return eu.setFromEuler(this),this.setFromQuaternion(eu,e)}equals(e){return e._x===this._x&&e._y===this._y&&e._z===this._z&&e._order===this._order}fromArray(e){return this._x=e[0],this._y=e[1],this._z=e[2],e[3]!==void 0&&(this._order=e[3]),this._onChangeCallback(),this}toArray(e=[],t=0){return e[t]=this._x,e[t+1]=this._y,e[t+2]=this._z,e[t+3]=this._order,e}_onChange(e){return this._onChangeCallback=e,this}_onChangeCallback(){}*[Symbol.iterator](){yield this._x,yield this._y,yield this._z,yield this._order}};An.DEFAULT_ORDER="XYZ";var zs=class{constructor(){this.mask=1}set(e){this.mask=(1<<e|0)>>>0}enable(e){this.mask|=1<<e|0}enableAll(){this.mask=-1}toggle(e){this.mask^=1<<e|0}disable(e){this.mask&=~(1<<e|0)}disableAll(){this.mask=0}test(e){return(this.mask&e.mask)!==0}isEnabled(e){return(this.mask&(1<<e|0))!==0}},r0=0,tu=new P,vs=new ui,en=new rt,ho=new P,cr=new P,o0=new P,a0=new ui,iu=new P(1,0,0),nu=new P(0,1,0),su=new P(0,0,1),ru={type:"added"},l0={type:"removed"},xs={type:"childadded",child:null},Cl={type:"childremoved",child:null},Yt=class i extends Hi{constructor(){super(),this.isObject3D=!0,Object.defineProperty(this,"id",{value:r0++}),this.uuid=Js(),this.name="",this.type="Object3D",this.parent=null,this.children=[],this.up=i.DEFAULT_UP.clone();let e=new P,t=new An,n=new ui,s=new P(1,1,1);function r(){n.setFromEuler(t,!1)}function o(){t.setFromQuaternion(n,void 0,!1)}t._onChange(r),n._onChange(o),Object.defineProperties(this,{position:{configurable:!0,enumerable:!0,value:e},rotation:{configurable:!0,enumerable:!0,value:t},quaternion:{configurable:!0,enumerable:!0,value:n},scale:{configurable:!0,enumerable:!0,value:s},modelViewMatrix:{value:new rt},normalMatrix:{value:new ze}}),this.matrix=new rt,this.matrixWorld=new rt,this.matrixAutoUpdate=i.DEFAULT_MATRIX_AUTO_UPDATE,this.matrixWorldAutoUpdate=i.DEFAULT_MATRIX_WORLD_AUTO_UPDATE,this.matrixWorldNeedsUpdate=!1,this.layers=new zs,this.visible=!0,this.castShadow=!1,this.receiveShadow=!1,this.frustumCulled=!0,this.renderOrder=0,this.animations=[],this.customDepthMaterial=void 0,this.customDistanceMaterial=void 0,this.static=!1,this.userData={},this.pivot=null}onBeforeShadow(){}onAfterShadow(){}onBeforeRender(){}onAfterRender(){}applyMatrix4(e){this.matrixAutoUpdate&&this.updateMatrix(),this.matrix.premultiply(e),this.matrix.decompose(this.position,this.quaternion,this.scale),this.pivot!==null&&this.position.copy(this.pivot).applyMatrix4(this.matrix).sub(this.pivot)}applyQuaternion(e){return this.quaternion.premultiply(e),this}setRotationFromAxisAngle(e,t){this.quaternion.setFromAxisAngle(e,t)}setRotationFromEuler(e){this.quaternion.setFromEuler(e,!0)}setRotationFromMatrix(e){this.quaternion.setFromRotationMatrix(e)}setRotationFromQuaternion(e){this.quaternion.copy(e)}rotateOnAxis(e,t){return vs.setFromAxisAngle(e,t),this.quaternion.multiply(vs),this}rotateOnWorldAxis(e,t){return vs.setFromAxisAngle(e,t),this.quaternion.premultiply(vs),this}rotateX(e){return this.rotateOnAxis(iu,e)}rotateY(e){return this.rotateOnAxis(nu,e)}rotateZ(e){return this.rotateOnAxis(su,e)}translateOnAxis(e,t){return tu.copy(e).applyQuaternion(this.quaternion),this.position.add(tu.multiplyScalar(t)),this}translateX(e){return this.translateOnAxis(iu,e)}translateY(e){return this.translateOnAxis(nu,e)}translateZ(e){return this.translateOnAxis(su,e)}localToWorld(e){return this.updateWorldMatrix(!0,!1),e.applyMatrix4(this.matrixWorld)}worldToLocal(e){return this.updateWorldMatrix(!0,!1),e.applyMatrix4(en.copy(this.matrixWorld).invert())}lookAt(e,t,n){e.isVector3?ho.copy(e):ho.set(e,t,n);let s=this.parent;this.updateWorldMatrix(!0,!1),cr.setFromMatrixPosition(this.matrixWorld),this.isCamera||this.isLight?en.lookAt(cr,ho,this.up):en.lookAt(ho,cr,this.up),this.quaternion.setFromRotationMatrix(en),s&&(en.extractRotation(s.matrixWorld),vs.setFromRotationMatrix(en),this.quaternion.premultiply(vs.invert()))}add(e){if(arguments.length>1){for(let t=0;t<arguments.length;t++)this.add(arguments[t]);return this}return e===this?(Fe("Object3D.add: object can't be added as a child of itself.",e),this):(e&&e.isObject3D?(e.removeFromParent(),e.parent=this,this.children.push(e),e.dispatchEvent(ru),xs.child=e,this.dispatchEvent(xs),xs.child=null):Fe("Object3D.add: object not an instance of THREE.Object3D.",e),this)}remove(e){if(arguments.length>1){for(let n=0;n<arguments.length;n++)this.remove(arguments[n]);return this}let t=this.children.indexOf(e);return t!==-1&&(e.parent=null,this.children.splice(t,1),e.dispatchEvent(l0),Cl.child=e,this.dispatchEvent(Cl),Cl.child=null),this}removeFromParent(){let e=this.parent;return e!==null&&e.remove(this),this}clear(){return this.remove(...this.children)}attach(e){return this.updateWorldMatrix(!0,!1),en.copy(this.matrixWorld).invert(),e.parent!==null&&(e.parent.updateWorldMatrix(!0,!1),en.multiply(e.parent.matrixWorld)),e.applyMatrix4(en),e.removeFromParent(),e.parent=this,this.children.push(e),e.updateWorldMatrix(!1,!0),e.dispatchEvent(ru),xs.child=e,this.dispatchEvent(xs),xs.child=null,this}getObjectById(e){return this.getObjectByProperty("id",e)}getObjectByName(e){return this.getObjectByProperty("name",e)}getObjectByProperty(e,t){if(this[e]===t)return this;for(let n=0,s=this.children.length;n<s;n++){let o=this.children[n].getObjectByProperty(e,t);if(o!==void 0)return o}}getObjectsByProperty(e,t,n=[]){this[e]===t&&n.push(this);let s=this.children;for(let r=0,o=s.length;r<o;r++)s[r].getObjectsByProperty(e,t,n);return n}getWorldPosition(e){return this.updateWorldMatrix(!0,!1),e.setFromMatrixPosition(this.matrixWorld)}getWorldQuaternion(e){return this.updateWorldMatrix(!0,!1),this.matrixWorld.decompose(cr,e,o0),e}getWorldScale(e){return this.updateWorldMatrix(!0,!1),this.matrixWorld.decompose(cr,a0,e),e}getWorldDirection(e){this.updateWorldMatrix(!0,!1);let t=this.matrixWorld.elements;return e.set(t[8],t[9],t[10]).normalize()}raycast(){}intersectsFrustum(){return!0}traverse(e){e(this);let t=this.children;for(let n=0,s=t.length;n<s;n++)t[n].traverse(e)}traverseVisible(e){if(this.visible===!1)return;e(this);let t=this.children;for(let n=0,s=t.length;n<s;n++)t[n].traverseVisible(e)}traverseAncestors(e){let t=this.parent;t!==null&&(e(t),t.traverseAncestors(e))}updateMatrix(){this.matrix.compose(this.position,this.quaternion,this.scale);let e=this.pivot;if(e!==null){let t=e.x,n=e.y,s=e.z,r=this.matrix.elements;r[12]+=t-r[0]*t-r[4]*n-r[8]*s,r[13]+=n-r[1]*t-r[5]*n-r[9]*s,r[14]+=s-r[2]*t-r[6]*n-r[10]*s}this.matrixWorldNeedsUpdate=!0}updateMatrixWorld(e){this.matrixAutoUpdate&&this.updateMatrix(),(this.matrixWorldNeedsUpdate||e)&&(this.matrixWorldAutoUpdate===!0&&(this.parent===null?this.matrixWorld.copy(this.matrix):this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix)),this.matrixWorldNeedsUpdate=!1,e=!0);let t=this.children;for(let n=0,s=t.length;n<s;n++)t[n].updateMatrixWorld(e)}updateWorldMatrix(e,t,n=!1){let s=this.parent;if(e===!0&&s!==null&&s.updateWorldMatrix(!0,!1),this.matrixAutoUpdate&&this.updateMatrix(),(this.matrixWorldNeedsUpdate||n)&&(this.matrixWorldAutoUpdate===!0&&(this.parent===null?this.matrixWorld.copy(this.matrix):this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix)),this.matrixWorldNeedsUpdate=!1,n=!0),t===!0){let r=this.children;for(let o=0,a=r.length;o<a;o++)r[o].updateWorldMatrix(!1,!0,n)}}toJSON(e){let t=e===void 0||typeof e=="string",n={};t&&(e={geometries:{},materials:{},textures:{},images:{},shapes:{},skeletons:{},animations:{},nodes:{}},n.metadata={version:4.7,type:"Object",generator:"Object3D.toJSON"});let s={};s.uuid=this.uuid,s.type=this.type,s.name=this.name,s.castShadow=this.castShadow,s.receiveShadow=this.receiveShadow,s.visible=this.visible,s.frustumCulled=this.frustumCulled,s.renderOrder=this.renderOrder,s.static=this.static,s.matrixAutoUpdate=this.matrixAutoUpdate,Object.keys(this.userData).length>0&&(s.userData=this.userData),s.layers=this.layers.mask,s.matrix=this.matrix.toArray(),s.up=this.up.toArray(),this.pivot!==null&&(s.pivot=this.pivot.toArray()),this.morphTargetDictionary!==void 0&&(s.morphTargetDictionary=Object.assign({},this.morphTargetDictionary)),this.morphTargetInfluences!==void 0&&(s.morphTargetInfluences=this.morphTargetInfluences.slice()),this.isInstancedMesh&&(s.type="InstancedMesh",s.count=this.count,s.instanceMatrix=this.instanceMatrix.toJSON(),this.instanceColor!==null&&(s.instanceColor=this.instanceColor.toJSON())),this.isBatchedMesh&&(s.type="BatchedMesh",s.perObjectFrustumCulled=this.perObjectFrustumCulled,s.sortObjects=this.sortObjects,s.drawRanges=this._drawRanges,s.reservedRanges=this._reservedRanges,s.geometryInfo=this._geometryInfo.map(a=>({...a,boundingBox:a.boundingBox?a.boundingBox.toJSON():void 0,boundingSphere:a.boundingSphere?a.boundingSphere.toJSON():void 0})),s.instanceInfo=this._instanceInfo.map(a=>({...a})),s.availableInstanceIds=this._availableInstanceIds.slice(),s.availableGeometryIds=this._availableGeometryIds.slice(),s.nextIndexStart=this._nextIndexStart,s.nextVertexStart=this._nextVertexStart,s.geometryCount=this._geometryCount,s.maxInstanceCount=this._maxInstanceCount,s.maxVertexCount=this._maxVertexCount,s.maxIndexCount=this._maxIndexCount,s.geometryInitialized=this._geometryInitialized,s.matricesTexture=this._matricesTexture.toJSON(e),s.indirectTexture=this._indirectTexture.toJSON(e),this._colorsTexture!==null&&(s.colorsTexture=this._colorsTexture.toJSON(e)),this.boundingSphere!==null&&(s.boundingSphere=this.boundingSphere.toJSON()),this.boundingBox!==null&&(s.boundingBox=this.boundingBox.toJSON()));function r(a,l){return a[l.uuid]===void 0&&(a[l.uuid]=l.toJSON(e)),l.uuid}if(this.isScene)this.background&&(this.background.isColor?s.background=this.background.toJSON():this.background.isTexture&&(s.background=this.background.toJSON(e).uuid)),this.environment&&this.environment.isTexture&&this.environment.isRenderTargetTexture!==!0&&(s.environment=this.environment.toJSON(e).uuid);else if(this.isMesh||this.isLine||this.isPoints){s.geometry=r(e.geometries,this.geometry);let a=this.geometry.parameters;if(a!==void 0&&a.shapes!==void 0){let l=a.shapes;if(Array.isArray(l))for(let c=0,h=l.length;c<h;c++){let d=l[c];r(e.shapes,d)}else r(e.shapes,l)}}if(this.isSkinnedMesh&&(s.bindMode=this.bindMode,s.bindMatrix=this.bindMatrix.toArray(),this.skeleton!==void 0&&(r(e.skeletons,this.skeleton),s.skeleton=this.skeleton.uuid)),this.material!==void 0)if(Array.isArray(this.material)){let a=[];for(let l=0,c=this.material.length;l<c;l++)a.push(r(e.materials,this.material[l]));s.material=a}else s.material=r(e.materials,this.material);if(this.children.length>0){s.children=[];for(let a=0;a<this.children.length;a++)s.children.push(this.children[a].toJSON(e).object)}if(this.animations.length>0){s.animations=[];for(let a=0;a<this.animations.length;a++){let l=this.animations[a];s.animations.push(r(e.animations,l))}}if(t){let a=o(e.geometries),l=o(e.materials),c=o(e.textures),h=o(e.images),d=o(e.shapes),u=o(e.skeletons),f=o(e.animations),g=o(e.nodes);a.length>0&&(n.geometries=a),l.length>0&&(n.materials=l),c.length>0&&(n.textures=c),h.length>0&&(n.images=h),d.length>0&&(n.shapes=d),u.length>0&&(n.skeletons=u),f.length>0&&(n.animations=f),g.length>0&&(n.nodes=g)}return n.object=s,n;function o(a){let l=[];for(let c in a){let h=a[c];delete h.metadata,l.push(h)}return l}}clone(e){return new this.constructor().copy(this,e)}copy(e,t=!0){if(this.name=e.name,this.up.copy(e.up),this.position.copy(e.position),this.rotation.order=e.rotation.order,this.quaternion.copy(e.quaternion),this.scale.copy(e.scale),this.pivot=e.pivot!==null?e.pivot.clone():null,this.matrix.copy(e.matrix),this.matrixWorld.copy(e.matrixWorld),this.matrixAutoUpdate=e.matrixAutoUpdate,this.matrixWorldAutoUpdate=e.matrixWorldAutoUpdate,this.matrixWorldNeedsUpdate=e.matrixWorldNeedsUpdate,this.layers.mask=e.layers.mask,this.visible=e.visible,this.castShadow=e.castShadow,this.receiveShadow=e.receiveShadow,this.frustumCulled=e.frustumCulled,this.renderOrder=e.renderOrder,this.static=e.static,this.animations=e.animations.slice(),this.userData=JSON.parse(JSON.stringify(e.userData)),t===!0)for(let n=0;n<e.children.length;n++){let s=e.children[n];this.add(s.clone())}return this}dispose(){this.dispatchEvent({type:"dispose"})}};Yt.DEFAULT_UP=new P(0,1,0);Yt.DEFAULT_MATRIX_AUTO_UPDATE=!0;Yt.DEFAULT_MATRIX_WORLD_AUTO_UPDATE=!0;var Vt=class extends Yt{constructor(){super(),this.isGroup=!0,this.type="Group"}},c0={type:"move"},Os=class{constructor(){this._targetRay=null,this._grip=null,this._hand=null}getHandSpace(){return this._hand===null&&(this._hand=new Vt,this._hand.matrixAutoUpdate=!1,this._hand.visible=!1,this._hand.joints={},this._hand.inputState={pinching:!1}),this._hand}getTargetRaySpace(){return this._targetRay===null&&(this._targetRay=new Vt,this._targetRay.matrixAutoUpdate=!1,this._targetRay.visible=!1,this._targetRay.hasLinearVelocity=!1,this._targetRay.linearVelocity=new P,this._targetRay.hasAngularVelocity=!1,this._targetRay.angularVelocity=new P),this._targetRay}getGripSpace(){return this._grip===null&&(this._grip=new Vt,this._grip.matrixAutoUpdate=!1,this._grip.visible=!1,this._grip.hasLinearVelocity=!1,this._grip.linearVelocity=new P,this._grip.hasAngularVelocity=!1,this._grip.angularVelocity=new P,this._grip.eventsEnabled=!1),this._grip}dispatchEvent(e){return this._targetRay!==null&&this._targetRay.dispatchEvent(e),this._grip!==null&&this._grip.dispatchEvent(e),this._hand!==null&&this._hand.dispatchEvent(e),this}connect(e){if(e&&e.hand){let t=this._hand;if(t)for(let n of e.hand.values())this._getHandJoint(t,n)}return this.dispatchEvent({type:"connected",data:e}),this}disconnect(e){return this.dispatchEvent({type:"disconnected",data:e}),this._targetRay!==null&&(this._targetRay.visible=!1),this._grip!==null&&(this._grip.visible=!1),this._hand!==null&&(this._hand.visible=!1),this}update(e,t,n){let s=null,r=null,o=null,a=this._targetRay,l=this._grip,c=this._hand;if(e&&t.session.visibilityState!=="visible-blurred"){if(c&&e.hand){o=!0;for(let x of e.hand.values()){let m=t.getJointPose(x,n),p=this._getHandJoint(c,x);m!==null&&(p.matrix.fromArray(m.transform.matrix),p.matrix.decompose(p.position,p.quaternion,p.scale),p.matrixWorldNeedsUpdate=!0,p.jointRadius=m.radius),p.visible=m!==null}let h=c.joints["index-finger-tip"],d=c.joints["thumb-tip"],u=h.position.distanceTo(d.position),f=.02,g=.005;c.inputState.pinching&&u>f+g?(c.inputState.pinching=!1,this.dispatchEvent({type:"pinchend",handedness:e.handedness,target:this})):!c.inputState.pinching&&u<=f-g&&(c.inputState.pinching=!0,this.dispatchEvent({type:"pinchstart",handedness:e.handedness,target:this}))}else l!==null&&e.gripSpace&&(r=t.getPose(e.gripSpace,n),r!==null&&(l.matrix.fromArray(r.transform.matrix),l.matrix.decompose(l.position,l.quaternion,l.scale),l.matrixWorldNeedsUpdate=!0,r.linearVelocity?(l.hasLinearVelocity=!0,l.linearVelocity.copy(r.linearVelocity)):l.hasLinearVelocity=!1,r.angularVelocity?(l.hasAngularVelocity=!0,l.angularVelocity.copy(r.angularVelocity)):l.hasAngularVelocity=!1,l.eventsEnabled&&l.dispatchEvent({type:"gripUpdated",data:e,target:this})));a!==null&&(s=t.getPose(e.targetRaySpace,n),s===null&&r!==null&&(s=r),s!==null&&(a.matrix.fromArray(s.transform.matrix),a.matrix.decompose(a.position,a.quaternion,a.scale),a.matrixWorldNeedsUpdate=!0,s.linearVelocity?(a.hasLinearVelocity=!0,a.linearVelocity.copy(s.linearVelocity)):a.hasLinearVelocity=!1,s.angularVelocity?(a.hasAngularVelocity=!0,a.angularVelocity.copy(s.angularVelocity)):a.hasAngularVelocity=!1,this.dispatchEvent(c0)))}return a!==null&&(a.visible=s!==null),l!==null&&(l.visible=r!==null),c!==null&&(c.visible=o!==null),this}_getHandJoint(e,t){if(e.joints[t.jointName]===void 0){let n=new Vt;n.matrixAutoUpdate=!1,n.visible=!1,e.joints[t.jointName]=n,e.add(n)}return e.joints[t.jointName]}},ld={aliceblue:15792383,antiquewhite:16444375,aqua:65535,aquamarine:8388564,azure:15794175,beige:16119260,bisque:16770244,black:0,blanchedalmond:16772045,blue:255,blueviolet:9055202,brown:10824234,burlywood:14596231,cadetblue:6266528,chartreuse:8388352,chocolate:13789470,coral:16744272,cornflowerblue:6591981,cornsilk:16775388,crimson:14423100,cyan:65535,darkblue:139,darkcyan:35723,darkgoldenrod:12092939,darkgray:11119017,darkgreen:25600,darkgrey:11119017,darkkhaki:12433259,darkmagenta:9109643,darkolivegreen:5597999,darkorange:16747520,darkorchid:10040012,darkred:9109504,darksalmon:15308410,darkseagreen:9419919,darkslateblue:4734347,darkslategray:3100495,darkslategrey:3100495,darkturquoise:52945,darkviolet:9699539,deeppink:16716947,deepskyblue:49151,dimgray:6908265,dimgrey:6908265,dodgerblue:2003199,firebrick:11674146,floralwhite:16775920,forestgreen:2263842,fuchsia:16711935,gainsboro:14474460,ghostwhite:16316671,gold:16766720,goldenrod:14329120,gray:8421504,green:32768,greenyellow:11403055,grey:8421504,honeydew:15794160,hotpink:16738740,indianred:13458524,indigo:4915330,ivory:16777200,khaki:15787660,lavender:15132410,lavenderblush:16773365,lawngreen:8190976,lemonchiffon:16775885,lightblue:11393254,lightcoral:15761536,lightcyan:14745599,lightgoldenrodyellow:16448210,lightgray:13882323,lightgreen:9498256,lightgrey:13882323,lightpink:16758465,lightsalmon:16752762,lightseagreen:2142890,lightskyblue:8900346,lightslategray:7833753,lightslategrey:7833753,lightsteelblue:11584734,lightyellow:16777184,lime:65280,limegreen:3329330,linen:16445670,magenta:16711935,maroon:8388608,mediumaquamarine:6737322,mediumblue:205,mediumorchid:12211667,mediumpurple:9662683,mediumseagreen:3978097,mediumslateblue:8087790,mediumspringgreen:64154,mediumturquoise:4772300,mediumvioletred:13047173,midnightblue:1644912,mintcream:16121850,mistyrose:16770273,moccasin:16770229,navajowhite:16768685,navy:128,oldlace:16643558,olive:8421376,olivedrab:7048739,orange:16753920,orangered:16729344,orchid:14315734,palegoldenrod:15657130,palegreen:10025880,paleturquoise:11529966,palevioletred:14381203,papayawhip:16773077,peachpuff:16767673,peru:13468991,pink:16761035,plum:14524637,powderblue:11591910,purple:8388736,rebeccapurple:6697881,red:16711680,rosybrown:12357519,royalblue:4286945,saddlebrown:9127187,salmon:16416882,sandybrown:16032864,seagreen:3050327,seashell:16774638,sienna:10506797,silver:12632256,skyblue:8900331,slateblue:6970061,slategray:7372944,slategrey:7372944,snow:16775930,springgreen:65407,steelblue:4620980,tan:13808780,teal:32896,thistle:14204888,tomato:16737095,turquoise:4251856,violet:15631086,wheat:16113331,white:16777215,whitesmoke:16119285,yellow:16776960,yellowgreen:10145074},bn={h:0,s:0,l:0},uo={h:0,s:0,l:0};function Rl(i,e,t){return t<0&&(t+=1),t>1&&(t-=1),t<1/6?i+(e-i)*6*t:t<1/2?e:t<2/3?i+(e-i)*6*(2/3-t):i}var L=class{constructor(e,t,n){return this.isColor=!0,this.r=1,this.g=1,this.b=1,this.set(e,t,n)}set(e,t,n){if(t===void 0&&n===void 0){let s=e;s&&s.isColor?this.copy(s):typeof s=="number"?this.setHex(s):typeof s=="string"&&this.setStyle(s)}else this.setRGB(e,t,n);return this}setScalar(e){return this.r=e,this.g=e,this.b=e,this}setHex(e,t=ci){return e=Math.floor(e),this.r=(e>>16&255)/255,this.g=(e>>8&255)/255,this.b=(e&255)/255,Ye.colorSpaceToWorking(this,t),this}setRGB(e,t,n,s=Ye.workingColorSpace){return this.r=e,this.g=t,this.b=n,Ye.colorSpaceToWorking(this,s),this}setHSL(e,t,n,s=Ye.workingColorSpace){if(e=Mc(e,1),t=Ze(t,0,1),n=Ze(n,0,1),t===0)this.r=this.g=this.b=n;else{let r=n<=.5?n*(1+t):n+t-n*t,o=2*n-r;this.r=Rl(o,r,e+1/3),this.g=Rl(o,r,e),this.b=Rl(o,r,e-1/3)}return Ye.colorSpaceToWorking(this,s),this}setStyle(e,t=ci){function n(r){r!==void 0&&parseFloat(r)<1&&Ue("Color: Alpha component of "+e+" will be ignored.")}let s;if(s=/^(\w+)\(([^\)]*)\)/.exec(e)){let r,o=s[1],a=s[2];switch(o){case"rgb":case"rgba":if(r=/^\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(a))return n(r[4]),this.setRGB(Math.min(255,parseInt(r[1],10))/255,Math.min(255,parseInt(r[2],10))/255,Math.min(255,parseInt(r[3],10))/255,t);if(r=/^\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(a))return n(r[4]),this.setRGB(Math.min(100,parseFloat(r[1]))/100,Math.min(100,parseFloat(r[2]))/100,Math.min(100,parseFloat(r[3]))/100,t);break;case"hsl":case"hsla":if(r=/^\s*([+-]?(?:\d+(?:\.\d+)?|\.\d+))\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(a))return n(r[4]),this.setHSL(parseFloat(r[1])/360,parseFloat(r[2])/100,parseFloat(r[3])/100,t);break;default:Ue("Color: Unknown color model "+e)}}else if(s=/^\#([A-Fa-f\d]+)$/.exec(e)){let r=s[1],o=r.length;if(o===3)return this.setRGB(parseInt(r.charAt(0),16)/15,parseInt(r.charAt(1),16)/15,parseInt(r.charAt(2),16)/15,t);if(o===6)return this.setHex(parseInt(r,16),t);Ue("Color: Invalid hex color "+e)}else if(e&&e.length>0)return this.setColorName(e,t);return this}setColorName(e,t=ci){let n=ld[e.toLowerCase()];return n!==void 0?this.setHex(n,t):Ue("Color: Unknown color "+e),this}clone(){return new this.constructor(this.r,this.g,this.b)}copy(e){return this.r=e.r,this.g=e.g,this.b=e.b,this}copySRGBToLinear(e){return this.r=ln(e.r),this.g=ln(e.g),this.b=ln(e.b),this}copyLinearToSRGB(e){return this.r=Rs(e.r),this.g=Rs(e.g),this.b=Rs(e.b),this}convertSRGBToLinear(){return this.copySRGBToLinear(this),this}convertLinearToSRGB(){return this.copyLinearToSRGB(this),this}getHex(e=ci){return Ye.workingToColorSpace(ei.copy(this),e),Math.round(Ze(ei.r*255,0,255))*65536+Math.round(Ze(ei.g*255,0,255))*256+Math.round(Ze(ei.b*255,0,255))}getHexString(e=ci){return("000000"+this.getHex(e).toString(16)).slice(-6)}getHSL(e,t=Ye.workingColorSpace){Ye.workingToColorSpace(ei.copy(this),t);let n=ei.r,s=ei.g,r=ei.b,o=Math.max(n,s,r),a=Math.min(n,s,r),l,c,h=(a+o)/2;if(a===o)l=0,c=0;else{let d=o-a;switch(c=h<=.5?d/(o+a):d/(2-o-a),o){case n:l=(s-r)/d+(s<r?6:0);break;case s:l=(r-n)/d+2;break;case r:l=(n-s)/d+4;break}l/=6}return e.h=l,e.s=c,e.l=h,e}getRGB(e,t=Ye.workingColorSpace){return Ye.workingToColorSpace(ei.copy(this),t),e.r=ei.r,e.g=ei.g,e.b=ei.b,e}getStyle(e=ci){Ye.workingToColorSpace(ei.copy(this),e);let t=ei.r,n=ei.g,s=ei.b;return e!==ci?`color(${e} ${t.toFixed(3)} ${n.toFixed(3)} ${s.toFixed(3)})`:`rgb(${Math.round(t*255)},${Math.round(n*255)},${Math.round(s*255)})`}offsetHSL(e,t,n){return this.getHSL(bn),this.setHSL(bn.h+e,bn.s+t,bn.l+n)}add(e){return this.r+=e.r,this.g+=e.g,this.b+=e.b,this}addColors(e,t){return this.r=e.r+t.r,this.g=e.g+t.g,this.b=e.b+t.b,this}addScalar(e){return this.r+=e,this.g+=e,this.b+=e,this}sub(e){return this.r=Math.max(0,this.r-e.r),this.g=Math.max(0,this.g-e.g),this.b=Math.max(0,this.b-e.b),this}multiply(e){return this.r*=e.r,this.g*=e.g,this.b*=e.b,this}multiplyScalar(e){return this.r*=e,this.g*=e,this.b*=e,this}lerp(e,t){return this.r+=(e.r-this.r)*t,this.g+=(e.g-this.g)*t,this.b+=(e.b-this.b)*t,this}lerpColors(e,t,n){return this.r=e.r+(t.r-e.r)*n,this.g=e.g+(t.g-e.g)*n,this.b=e.b+(t.b-e.b)*n,this}lerpHSL(e,t){this.getHSL(bn),e.getHSL(uo);let n=mr(bn.h,uo.h,t),s=mr(bn.s,uo.s,t),r=mr(bn.l,uo.l,t);return this.setHSL(n,s,r),this}setFromVector3(e){return this.r=e.x,this.g=e.y,this.b=e.z,this}applyMatrix3(e){let t=this.r,n=this.g,s=this.b,r=e.elements;return this.r=r[0]*t+r[3]*n+r[6]*s,this.g=r[1]*t+r[4]*n+r[7]*s,this.b=r[2]*t+r[5]*n+r[8]*s,this}equals(e){return e.r===this.r&&e.g===this.g&&e.b===this.b}fromArray(e,t=0){return this.r=e[t],this.g=e[t+1],this.b=e[t+2],this}toArray(e=[],t=0){return e[t]=this.r,e[t+1]=this.g,e[t+2]=this.b,e}fromBufferAttribute(e,t){return this.r=e.getX(t),this.g=e.getY(t),this.b=e.getZ(t),this}toJSON(){return this.getHex()}*[Symbol.iterator](){yield this.r,yield this.g,yield this.b}},ei=new L;L.NAMES=ld;var Cn=class extends Yt{constructor(){super(),this.isScene=!0,this.type="Scene",this.background=null,this.environment=null,this.fog=null,this.backgroundBlurriness=0,this.backgroundIntensity=1,this.backgroundRotation=new An,this.environmentIntensity=1,this.environmentRotation=new An,this.overrideMaterial=null,typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}copy(e,t){return super.copy(e,t),this.background=e.background!==null?e.background.clone():null,this.environment=e.environment!==null?e.environment.clone():null,this.fog=e.fog!==null?e.fog.clone():null,this.backgroundBlurriness=e.backgroundBlurriness,this.backgroundIntensity=e.backgroundIntensity,this.backgroundRotation.copy(e.backgroundRotation),this.environmentIntensity=e.environmentIntensity,this.environmentRotation.copy(e.environmentRotation),this.overrideMaterial=e.overrideMaterial!==null?e.overrideMaterial.clone():null,this.matrixAutoUpdate=e.matrixAutoUpdate,this}toJSON(e){let t=super.toJSON(e);return this.fog!==null&&(t.object.fog=this.fog.toJSON()),t.object.backgroundBlurriness=this.backgroundBlurriness,t.object.backgroundIntensity=this.backgroundIntensity,t.object.backgroundRotation=this.backgroundRotation.toArray(),t.object.environmentIntensity=this.environmentIntensity,t.object.environmentRotation=this.environmentRotation.toArray(),t}},Oi=new P,tn=new P,Pl=new P,nn=new P,ys=new P,_s=new P,ou=new P,Il=new P,Dl=new P,Ll=new P,Ul=new vt,Nl=new vt,Fl=new vt,on=class i{constructor(e=new P,t=new P,n=new P){this.a=e,this.b=t,this.c=n}static getNormal(e,t,n,s){s.subVectors(n,t),Oi.subVectors(e,t),s.cross(Oi);let r=s.lengthSq();return r>0?s.multiplyScalar(1/Math.sqrt(r)):s.set(0,0,0)}static getBarycoord(e,t,n,s,r){Oi.subVectors(s,t),tn.subVectors(n,t),Pl.subVectors(e,t);let o=Oi.dot(Oi),a=Oi.dot(tn),l=Oi.dot(Pl),c=tn.dot(tn),h=tn.dot(Pl),d=o*c-a*a;if(d===0)return r.set(0,0,0),null;let u=1/d,f=(c*l-a*h)*u,g=(o*h-a*l)*u;return r.set(1-f-g,g,f)}static containsPoint(e,t,n,s){return this.getBarycoord(e,t,n,s,nn)===null?!1:nn.x>=0&&nn.y>=0&&nn.x+nn.y<=1}static getInterpolation(e,t,n,s,r,o,a,l){return this.getBarycoord(e,t,n,s,nn)===null?(l.x=0,l.y=0,"z"in l&&(l.z=0),"w"in l&&(l.w=0),null):(l.setScalar(0),l.addScaledVector(r,nn.x),l.addScaledVector(o,nn.y),l.addScaledVector(a,nn.z),l)}static getInterpolatedAttribute(e,t,n,s,r,o){return Ul.setScalar(0),Nl.setScalar(0),Fl.setScalar(0),Ul.fromBufferAttribute(e,t),Nl.fromBufferAttribute(e,n),Fl.fromBufferAttribute(e,s),o.setScalar(0),o.addScaledVector(Ul,r.x),o.addScaledVector(Nl,r.y),o.addScaledVector(Fl,r.z),o}static isFrontFacing(e,t,n,s){return Oi.subVectors(n,t),tn.subVectors(e,t),Oi.cross(tn).dot(s)<0}set(e,t,n){return this.a.copy(e),this.b.copy(t),this.c.copy(n),this}setFromPointsAndIndices(e,t,n,s){return this.a.copy(e[t]),this.b.copy(e[n]),this.c.copy(e[s]),this}setFromAttributeAndIndices(e,t,n,s){return this.a.fromBufferAttribute(e,t),this.b.fromBufferAttribute(e,n),this.c.fromBufferAttribute(e,s),this}clone(){return new this.constructor().copy(this)}copy(e){return this.a.copy(e.a),this.b.copy(e.b),this.c.copy(e.c),this}getArea(){return Oi.subVectors(this.c,this.b),tn.subVectors(this.a,this.b),Oi.cross(tn).length()*.5}getMidpoint(e){return e.addVectors(this.a,this.b).add(this.c).multiplyScalar(1/3)}getNormal(e){return i.getNormal(this.a,this.b,this.c,e)}getPlane(e){return e.setFromCoplanarPoints(this.a,this.b,this.c)}getBarycoord(e,t){return i.getBarycoord(e,this.a,this.b,this.c,t)}getInterpolation(e,t,n,s,r){return i.getInterpolation(e,this.a,this.b,this.c,t,n,s,r)}containsPoint(e){return i.containsPoint(e,this.a,this.b,this.c)}isFrontFacing(e){return i.isFrontFacing(this.a,this.b,this.c,e)}intersectsBox(e){return e.intersectsTriangle(this)}closestPointToPoint(e,t){let n=this.a,s=this.b,r=this.c,o,a;ys.subVectors(s,n),_s.subVectors(r,n),Il.subVectors(e,n);let l=ys.dot(Il),c=_s.dot(Il);if(l<=0&&c<=0)return t.copy(n);Dl.subVectors(e,s);let h=ys.dot(Dl),d=_s.dot(Dl);if(h>=0&&d<=h)return t.copy(s);let u=l*d-h*c;if(u<=0&&l>=0&&h<=0&&l-h>0)return o=l/(l-h),t.copy(n).addScaledVector(ys,o);Ll.subVectors(e,r);let f=ys.dot(Ll),g=_s.dot(Ll);if(g>=0&&f<=g)return t.copy(r);let x=f*c-l*g;if(x<=0&&c>=0&&g<=0)return a=c/(c-g),t.copy(n).addScaledVector(_s,a);let m=h*g-f*d;if(m<=0&&d-h>=0&&f-g>=0)return ou.subVectors(r,s),a=(d-h)/(d-h+(f-g)),t.copy(s).addScaledVector(ou,a);let p=1/(m+x+u);return o=x*p,a=u*p,t.copy(n).addScaledVector(ys,o).addScaledVector(_s,a)}equals(e){return e.a.equals(this.a)&&e.b.equals(this.b)&&e.c.equals(this.c)}},Rn=class{constructor(e=new P(1/0,1/0,1/0),t=new P(-1/0,-1/0,-1/0)){this.isBox3=!0,this.min=e,this.max=t}set(e,t){return this.min.copy(e),this.max.copy(t),this}setFromArray(e){this.makeEmpty();for(let t=0,n=e.length;t<n;t+=3)this.expandByPoint(Bi.fromArray(e,t));return this}setFromBufferAttribute(e){this.makeEmpty();for(let t=0,n=e.count;t<n;t++)this.expandByPoint(Bi.fromBufferAttribute(e,t));return this}setFromPoints(e){this.makeEmpty();for(let t=0,n=e.length;t<n;t++)this.expandByPoint(e[t]);return this}setFromCenterAndSize(e,t){let n=Bi.copy(t).multiplyScalar(.5);return this.min.copy(e).sub(n),this.max.copy(e).add(n),this}setFromObject(e,t=!1){return this.makeEmpty(),this.expandByObject(e,t)}clone(){return new this.constructor().copy(this)}copy(e){return this.min.copy(e.min),this.max.copy(e.max),this}makeEmpty(){return this.min.x=this.min.y=this.min.z=1/0,this.max.x=this.max.y=this.max.z=-1/0,this}isEmpty(){return this.max.x<this.min.x||this.max.y<this.min.y||this.max.z<this.min.z}getCenter(e){return this.isEmpty()?e.set(0,0,0):e.addVectors(this.min,this.max).multiplyScalar(.5)}getSize(e){return this.isEmpty()?e.set(0,0,0):e.subVectors(this.max,this.min)}expandByPoint(e){return this.min.min(e),this.max.max(e),this}expandByVector(e){return this.min.sub(e),this.max.add(e),this}expandByScalar(e){return this.min.addScalar(-e),this.max.addScalar(e),this}expandByObject(e,t=!1){e.updateWorldMatrix(!1,!1);let n=e.geometry;if(n!==void 0){let r=n.getAttribute("position");if(t===!0&&r!==void 0&&e.isInstancedMesh!==!0&&e.isBatchedMesh!==!0)for(let o=0,a=r.count;o<a;o++)e.isMesh===!0?e.getVertexPosition(o,Bi):Bi.fromBufferAttribute(r,o),Bi.applyMatrix4(e.matrixWorld),this.expandByPoint(Bi);else e.boundingBox!==void 0?(e.boundingBox===null&&e.computeBoundingBox(),fo.copy(e.boundingBox)):(n.boundingBox===null&&n.computeBoundingBox(),fo.copy(n.boundingBox)),fo.applyMatrix4(e.matrixWorld),this.union(fo)}let s=e.children;for(let r=0,o=s.length;r<o;r++)this.expandByObject(s[r],t);return this}containsPoint(e){return e.x>=this.min.x&&e.x<=this.max.x&&e.y>=this.min.y&&e.y<=this.max.y&&e.z>=this.min.z&&e.z<=this.max.z}containsBox(e){return this.min.x<=e.min.x&&e.max.x<=this.max.x&&this.min.y<=e.min.y&&e.max.y<=this.max.y&&this.min.z<=e.min.z&&e.max.z<=this.max.z}getParameter(e,t){return t.set((e.x-this.min.x)/(this.max.x-this.min.x),(e.y-this.min.y)/(this.max.y-this.min.y),(e.z-this.min.z)/(this.max.z-this.min.z))}intersectsBox(e){return e.max.x>=this.min.x&&e.min.x<=this.max.x&&e.max.y>=this.min.y&&e.min.y<=this.max.y&&e.max.z>=this.min.z&&e.min.z<=this.max.z}intersectsSphere(e){return this.clampPoint(e.center,Bi),Bi.distanceToSquared(e.center)<=e.radius*e.radius}intersectsPlane(e){let t,n;return e.normal.x>0?(t=e.normal.x*this.min.x,n=e.normal.x*this.max.x):(t=e.normal.x*this.max.x,n=e.normal.x*this.min.x),e.normal.y>0?(t+=e.normal.y*this.min.y,n+=e.normal.y*this.max.y):(t+=e.normal.y*this.max.y,n+=e.normal.y*this.min.y),e.normal.z>0?(t+=e.normal.z*this.min.z,n+=e.normal.z*this.max.z):(t+=e.normal.z*this.max.z,n+=e.normal.z*this.min.z),t<=-e.constant&&n>=-e.constant}intersectsTriangle(e){if(this.isEmpty())return!1;this.getCenter(hr),po.subVectors(this.max,hr),Ms.subVectors(e.a,hr),Ss.subVectors(e.b,hr),bs.subVectors(e.c,hr),wn.subVectors(Ss,Ms),Tn.subVectors(bs,Ss),es.subVectors(Ms,bs);let t=[0,-wn.z,wn.y,0,-Tn.z,Tn.y,0,-es.z,es.y,wn.z,0,-wn.x,Tn.z,0,-Tn.x,es.z,0,-es.x,-wn.y,wn.x,0,-Tn.y,Tn.x,0,-es.y,es.x,0];return!kl(t,Ms,Ss,bs,po)||(t=[1,0,0,0,1,0,0,0,1],!kl(t,Ms,Ss,bs,po))?!1:(mo.crossVectors(wn,Tn),t=[mo.x,mo.y,mo.z],kl(t,Ms,Ss,bs,po))}clampPoint(e,t){return t.copy(e).clamp(this.min,this.max)}distanceToPoint(e){return this.clampPoint(e,Bi).distanceTo(e)}getBoundingSphere(e){return this.isEmpty()?e.makeEmpty():(this.getCenter(e.center),e.radius=this.getSize(Bi).length()*.5),e}intersect(e){return this.min.max(e.min),this.max.min(e.max),this.isEmpty()&&this.makeEmpty(),this}union(e){return this.min.min(e.min),this.max.max(e.max),this}applyMatrix4(e){return this.isEmpty()?this:(sn[0].set(this.min.x,this.min.y,this.min.z).applyMatrix4(e),sn[1].set(this.min.x,this.min.y,this.max.z).applyMatrix4(e),sn[2].set(this.min.x,this.max.y,this.min.z).applyMatrix4(e),sn[3].set(this.min.x,this.max.y,this.max.z).applyMatrix4(e),sn[4].set(this.max.x,this.min.y,this.min.z).applyMatrix4(e),sn[5].set(this.max.x,this.min.y,this.max.z).applyMatrix4(e),sn[6].set(this.max.x,this.max.y,this.min.z).applyMatrix4(e),sn[7].set(this.max.x,this.max.y,this.max.z).applyMatrix4(e),this.setFromPoints(sn),this)}translate(e){return this.min.add(e),this.max.add(e),this}equals(e){return e.min.equals(this.min)&&e.max.equals(this.max)}toJSON(){return{min:this.min.toArray(),max:this.max.toArray()}}fromJSON(e){return this.min.fromArray(e.min),this.max.fromArray(e.max),this}},sn=[new P,new P,new P,new P,new P,new P,new P,new P],Bi=new P,fo=new Rn,Ms=new P,Ss=new P,bs=new P,wn=new P,Tn=new P,es=new P,hr=new P,po=new P,mo=new P,ts=new P;function kl(i,e,t,n,s){for(let r=0,o=i.length-3;r<=o;r+=3){ts.fromArray(i,r);let a=s.x*Math.abs(ts.x)+s.y*Math.abs(ts.y)+s.z*Math.abs(ts.z),l=e.dot(ts),c=t.dot(ts),h=n.dot(ts);if(Math.max(-Math.max(l,c,h),Math.min(l,c,h))>a)return!1}return!0}var Rt=new P,go=new oe,h0=0,He=class extends Hi{constructor(e,t,n=!1){if(super(),Array.isArray(e))throw new TypeError("THREE.BufferAttribute: array should be a Typed Array.");this.isBufferAttribute=!0,Object.defineProperty(this,"id",{value:h0++}),this.name="",this.array=e,this.itemSize=t,this.count=e!==void 0?e.length/t:0,this.normalized=n,this.usage=td,this.updateRanges=[],this.gpuType=Wi,this.version=0,this._normalizationScale=e!==void 0?bc(e):void 0}onUploadCallback(){}set needsUpdate(e){e===!0&&this.version++}setUsage(e){return this.usage=e,this}addUpdateRange(e,t){this.updateRanges.push({start:e,count:t})}clearUpdateRanges(){this.updateRanges.length=0}copy(e){return this.name=e.name,this.array=new e.array.constructor(e.array),this.itemSize=e.itemSize,this.count=e.count,this.normalized=e.normalized,this.usage=e.usage,this.gpuType=e.gpuType,this._normalizationScale=e._normalizationScale,this}copyAt(e,t,n){e*=this.itemSize,n*=t.itemSize;for(let s=0,r=this.itemSize;s<r;s++)this.array[e+s]=t.array[n+s];return this}copyArray(e){return this.array.set(e),this}applyMatrix3(e){if(this.itemSize===2)for(let t=0,n=this.count;t<n;t++)go.fromBufferAttribute(this,t),go.applyMatrix3(e),this.setXY(t,go.x,go.y);else if(this.itemSize===3)for(let t=0,n=this.count;t<n;t++)Rt.fromBufferAttribute(this,t),Rt.applyMatrix3(e),this.setXYZ(t,Rt.x,Rt.y,Rt.z);return this}applyMatrix4(e){for(let t=0,n=this.count;t<n;t++)Rt.fromBufferAttribute(this,t),Rt.applyMatrix4(e),this.setXYZ(t,Rt.x,Rt.y,Rt.z);return this}applyNormalMatrix(e){for(let t=0,n=this.count;t<n;t++)Rt.fromBufferAttribute(this,t),Rt.applyNormalMatrix(e),this.setXYZ(t,Rt.x,Rt.y,Rt.z);return this}transformDirection(e){for(let t=0,n=this.count;t<n;t++)Rt.fromBufferAttribute(this,t),Rt.transformDirection(e),this.setXYZ(t,Rt.x,Rt.y,Rt.z);return this}set(e,t=0){return this.array.set(e,t),this}getComponent(e,t){let n=this.array[e*this.itemSize+t];return this.normalized&&(n=this._denormalize(n)),n}setComponent(e,t,n){return this.normalized&&(n=this._normalize(n)),this.array[e*this.itemSize+t]=n,this}getX(e){let t=this.array[e*this.itemSize];return this.normalized&&(t=this._denormalize(t)),t}setX(e,t){return this.normalized&&(t=this._normalize(t)),this.array[e*this.itemSize]=t,this}getY(e){let t=this.array[e*this.itemSize+1];return this.normalized&&(t=this._denormalize(t)),t}setY(e,t){return this.normalized&&(t=this._normalize(t)),this.array[e*this.itemSize+1]=t,this}getZ(e){let t=this.array[e*this.itemSize+2];return this.normalized&&(t=this._denormalize(t)),t}setZ(e,t){return this.normalized&&(t=this._normalize(t)),this.array[e*this.itemSize+2]=t,this}getW(e){let t=this.array[e*this.itemSize+3];return this.normalized&&(t=this._denormalize(t)),t}setW(e,t){return this.normalized&&(t=this._normalize(t)),this.array[e*this.itemSize+3]=t,this}setXY(e,t,n){return e*=this.itemSize,this.normalized&&(t=this._normalize(t),n=this._normalize(n)),this.array[e+0]=t,this.array[e+1]=n,this}setXYZ(e,t,n,s){return e*=this.itemSize,this.normalized&&(t=this._normalize(t),n=this._normalize(n),s=this._normalize(s)),this.array[e+0]=t,this.array[e+1]=n,this.array[e+2]=s,this}setXYZW(e,t,n,s,r){return e*=this.itemSize,this.normalized&&(t=this._normalize(t),n=this._normalize(n),s=this._normalize(s),r=this._normalize(r)),this.array[e+0]=t,this.array[e+1]=n,this.array[e+2]=s,this.array[e+3]=r,this}onUpload(e){return this.onUploadCallback=e,this}clone(){return new this.constructor(this.array,this.itemSize).copy(this)}toJSON(){let e={itemSize:this.itemSize,type:this.array.constructor.name,array:Array.from(this.array),normalized:this.normalized};return e.name=this.name,e.usage=this.usage,e.gpuType=this.gpuType,e}dispose(){this.dispatchEvent({type:"dispose"})}_denormalize(e){let t=this._normalizationScale;return t!==void 0?Math.max(e/t,-1):od(e,this.array)}_normalize(e){let t=this._normalizationScale;return t!==void 0?Math.round(e*t):ad(e,this.array)}};var _r=class extends He{constructor(e,t,n){super(new Uint16Array(e),t,n)}};var Mr=class extends He{constructor(e,t,n){super(new Uint32Array(e),t,n)}};var Ke=class extends He{constructor(e,t,n){super(new Float32Array(e),t,n)}},u0=new Rn,ur=new P,zl=new P,Pn=class{constructor(e=new P,t=-1){this.isSphere=!0,this.center=e,this.radius=t}set(e,t){return this.center.copy(e),this.radius=t,this}setFromPoints(e,t){let n=this.center;t!==void 0?n.copy(t):u0.setFromPoints(e).getCenter(n);let s=0;for(let r=0,o=e.length;r<o;r++)s=Math.max(s,n.distanceToSquared(e[r]));return this.radius=Math.sqrt(s),this}copy(e){return this.center.copy(e.center),this.radius=e.radius,this}isEmpty(){return this.radius<0}makeEmpty(){return this.center.set(0,0,0),this.radius=-1,this}containsPoint(e){return e.distanceToSquared(this.center)<=this.radius*this.radius}distanceToPoint(e){return e.distanceTo(this.center)-this.radius}intersectsSphere(e){let t=this.radius+e.radius;return e.center.distanceToSquared(this.center)<=t*t}intersectsBox(e){return e.intersectsSphere(this)}intersectsPlane(e){return Math.abs(e.distanceToPoint(this.center))<=this.radius}clampPoint(e,t){let n=this.center.distanceToSquared(e);return t.copy(e),n>this.radius*this.radius&&(t.sub(this.center).normalize(),t.multiplyScalar(this.radius).add(this.center)),t}getBoundingBox(e){return this.isEmpty()?(e.makeEmpty(),e):(e.set(this.center,this.center),e.expandByScalar(this.radius),e)}applyMatrix4(e){return this.center.applyMatrix4(e),this.radius=this.radius*e.getMaxScaleOnAxis(),this}translate(e){return this.center.add(e),this}expandByPoint(e){if(this.isEmpty())return this.center.copy(e),this.radius=0,this;ur.subVectors(e,this.center);let t=ur.lengthSq();if(t>this.radius*this.radius){let n=Math.sqrt(t),s=(n-this.radius)*.5;this.center.addScaledVector(ur,s/n),this.radius+=s}return this}union(e){return e.isEmpty()?this:this.isEmpty()?(this.copy(e),this):(this.center.equals(e.center)===!0?this.radius=Math.max(this.radius,e.radius):(zl.subVectors(e.center,this.center).setLength(e.radius),this.expandByPoint(ur.copy(e.center).add(zl)),this.expandByPoint(ur.copy(e.center).sub(zl))),this)}equals(e){return e.center.equals(this.center)&&e.radius===this.radius}clone(){return new this.constructor().copy(this)}toJSON(){return{radius:this.radius,center:this.center.toArray()}}fromJSON(e){return this.radius=e.radius,this.center.fromArray(e.center),this}},d0=0,Li=new rt,Ol=new Yt,ws=new P,Ti=new Rn,dr=new Rn,Ht=new P,ut=class i extends Hi{constructor(){super(),this.isBufferGeometry=!0,Object.defineProperty(this,"id",{value:d0++}),this.uuid=Js(),this.name="",this.type="BufferGeometry",this.index=null,this.indirect=null,this.indirectOffset=0,this.attributes={},this.morphAttributes={},this.morphTargetsRelative=!1,this.groups=[],this.boundingBox=null,this.boundingSphere=null,this.drawRange={start:0,count:1/0},this.userData={},this._transformed=!1}getIndex(){return this.index}setIndex(e){return Array.isArray(e)?this.index=new(kg(e)?Mr:_r)(e,1):this.index=e,this}setIndirect(e,t=0){return this.indirect=e,this.indirectOffset=t,this}getIndirect(){return this.indirect}getAttribute(e){return this.attributes[e]}setAttribute(e,t){return this.attributes[e]=t,this}deleteAttribute(e){return delete this.attributes[e],this}hasAttribute(e){return this.attributes[e]!==void 0}addGroup(e,t,n=0){this.groups.push({start:e,count:t,materialIndex:n})}clearGroups(){this.groups=[]}setDrawRange(e,t){this.drawRange.start=e,this.drawRange.count=t}applyMatrix4(e){let t=this.attributes.position;t!==void 0&&(t.applyMatrix4(e),t.needsUpdate=!0);let n=this.attributes.normal;if(n!==void 0){let r=new ze().getNormalMatrix(e);n.applyNormalMatrix(r),n.needsUpdate=!0}let s=this.attributes.tangent;return s!==void 0&&(s.transformDirection(e),s.needsUpdate=!0),this.boundingBox!==null&&this.computeBoundingBox(),this.boundingSphere!==null&&this.computeBoundingSphere(),this._transformed=!0,this}applyQuaternion(e){return Li.makeRotationFromQuaternion(e),this.applyMatrix4(Li),this}rotateX(e){return Li.makeRotationX(e),this.applyMatrix4(Li),this}rotateY(e){return Li.makeRotationY(e),this.applyMatrix4(Li),this}rotateZ(e){return Li.makeRotationZ(e),this.applyMatrix4(Li),this}translate(e,t,n){return Li.makeTranslation(e,t,n),this.applyMatrix4(Li),this}scale(e,t,n){return Li.makeScale(e,t,n),this.applyMatrix4(Li),this}lookAt(e){return Ol.lookAt(e),Ol.updateMatrix(),this.applyMatrix4(Ol.matrix),this}center(){return this.computeBoundingBox(),this.boundingBox.getCenter(ws).negate(),this.translate(ws.x,ws.y,ws.z),this}setFromPoints(e){let t=this.getAttribute("position");if(t===void 0){let n=[];for(let s=0,r=e.length;s<r;s++){let o=e[s];n.push(o.x,o.y,o.z||0)}this.setAttribute("position",new Ke(n,3))}else{let n=Math.min(e.length,t.count);for(let s=0;s<n;s++){let r=e[s];t.setXYZ(s,r.x,r.y,r.z||0)}e.length>t.count&&Ue("BufferGeometry: Buffer size too small for points data. Use .dispose() and create a new geometry."),t.needsUpdate=!0}return this}computeBoundingBox(){this.boundingBox===null&&(this.boundingBox=new Rn);let e=this.attributes.position,t=this.morphAttributes.position;if(e&&e.isGLBufferAttribute){Fe("BufferGeometry.computeBoundingBox(): GLBufferAttribute requires a manual bounding box.",this),this.boundingBox.set(new P(-1/0,-1/0,-1/0),new P(1/0,1/0,1/0));return}if(e!==void 0){if(this.boundingBox.setFromBufferAttribute(e),t)for(let n=0,s=t.length;n<s;n++){let r=t[n];Ti.setFromBufferAttribute(r),this.morphTargetsRelative?(Ht.addVectors(this.boundingBox.min,Ti.min),this.boundingBox.expandByPoint(Ht),Ht.addVectors(this.boundingBox.max,Ti.max),this.boundingBox.expandByPoint(Ht)):(this.boundingBox.expandByPoint(Ti.min),this.boundingBox.expandByPoint(Ti.max))}}else this.boundingBox.makeEmpty();(isNaN(this.boundingBox.min.x)||isNaN(this.boundingBox.min.y)||isNaN(this.boundingBox.min.z))&&Fe('BufferGeometry.computeBoundingBox(): Computed min/max have NaN values. The "position" attribute is likely to have NaN values.',this)}computeBoundingSphere(){this.boundingSphere===null&&(this.boundingSphere=new Pn);let e=this.attributes.position,t=this.morphAttributes.position;if(e&&e.isGLBufferAttribute){Fe("BufferGeometry.computeBoundingSphere(): GLBufferAttribute requires a manual bounding sphere.",this),this.boundingSphere.set(new P,1/0);return}if(e){let n=this.boundingSphere.center;if(Ti.setFromBufferAttribute(e),t)for(let r=0,o=t.length;r<o;r++){let a=t[r];dr.setFromBufferAttribute(a),this.morphTargetsRelative?(Ht.addVectors(Ti.min,dr.min),Ti.expandByPoint(Ht),Ht.addVectors(Ti.max,dr.max),Ti.expandByPoint(Ht)):(Ti.expandByPoint(dr.min),Ti.expandByPoint(dr.max))}Ti.getCenter(n);let s=0;for(let r=0,o=e.count;r<o;r++)Ht.fromBufferAttribute(e,r),s=Math.max(s,n.distanceToSquared(Ht));if(t)for(let r=0,o=t.length;r<o;r++){let a=t[r],l=this.morphTargetsRelative;for(let c=0,h=a.count;c<h;c++)Ht.fromBufferAttribute(a,c),l&&(ws.fromBufferAttribute(e,c),Ht.add(ws)),s=Math.max(s,n.distanceToSquared(Ht))}this.boundingSphere.radius=Math.sqrt(s),isNaN(this.boundingSphere.radius)&&Fe('BufferGeometry.computeBoundingSphere(): Computed radius is NaN. The "position" attribute is likely to have NaN values.',this)}}computeTangents(){let e=this.index,t=this.attributes;if(e===null||t.position===void 0||t.normal===void 0||t.uv===void 0){Fe("BufferGeometry: .computeTangents() failed. Missing required attributes (index, position, normal or uv)");return}let n=t.position,s=t.normal,r=t.uv,o=this.getAttribute("tangent");(o===void 0||o.count!==n.count)&&(o=new He(new Float32Array(4*n.count),4),this.setAttribute("tangent",o));let a=[],l=[],c=new Uint8Array(n.count);for(let I=0;I<n.count;I++)a[I]=new P,l[I]=new P;let h=new P,d=new P,u=new P,f=new oe,g=new oe,x=new oe,m=new P,p=new P;function y(I,R,U){c[I]=c[R]=c[U]=1,h.fromBufferAttribute(n,I),d.fromBufferAttribute(n,R),u.fromBufferAttribute(n,U),f.fromBufferAttribute(r,I),g.fromBufferAttribute(r,R),x.fromBufferAttribute(r,U),d.sub(h),u.sub(h),g.sub(f),x.sub(f);let F=1/(g.x*x.y-x.x*g.y);isFinite(F)&&(m.copy(d).multiplyScalar(x.y).addScaledVector(u,-g.y).multiplyScalar(F),p.copy(u).multiplyScalar(g.x).addScaledVector(d,-x.x).multiplyScalar(F),a[I].add(m),a[R].add(m),a[U].add(m),l[I].add(p),l[R].add(p),l[U].add(p))}let E=this.groups;E.length===0&&(E=[{start:0,count:e.count}]);for(let I=0,R=E.length;I<R;++I){let U=E[I],F=U.start,O=U.count;for(let C=F,k=F+O;C<k;C+=3)y(e.getX(C+0),e.getX(C+1),e.getX(C+2))}let _=new P,T=new P,w=new P,v=new P;function S(I){w.fromBufferAttribute(s,I),v.copy(w);let R=a[I];_.copy(R),_.sub(w.multiplyScalar(w.dot(R))).normalize(),T.crossVectors(v,R);let F=T.dot(l[I])<0?-1:1;o.setXYZW(I,_.x,_.y,_.z,F)}for(let I=0,R=n.count;I<R;++I)c[I]&&S(I);this._transformed=!0}computeVertexNormals(){let e=this.index,t=this.getAttribute("position");if(t!==void 0){let n=this.getAttribute("normal");if(n===void 0||n.count!==t.count)n=new He(new Float32Array(t.count*3),3),this.setAttribute("normal",n);else for(let u=0,f=n.count;u<f;u++)n.setXYZ(u,0,0,0);let s=new P,r=new P,o=new P,a=new P,l=new P,c=new P,h=new P,d=new P;if(e)for(let u=0,f=e.count;u<f;u+=3){let g=e.getX(u+0),x=e.getX(u+1),m=e.getX(u+2);s.fromBufferAttribute(t,g),r.fromBufferAttribute(t,x),o.fromBufferAttribute(t,m),h.subVectors(o,r),d.subVectors(s,r),h.cross(d),a.fromBufferAttribute(n,g),l.fromBufferAttribute(n,x),c.fromBufferAttribute(n,m),a.add(h),l.add(h),c.add(h),n.setXYZ(g,a.x,a.y,a.z),n.setXYZ(x,l.x,l.y,l.z),n.setXYZ(m,c.x,c.y,c.z)}else for(let u=0,f=t.count;u<f;u+=3)s.fromBufferAttribute(t,u+0),r.fromBufferAttribute(t,u+1),o.fromBufferAttribute(t,u+2),h.subVectors(o,r),d.subVectors(s,r),h.cross(d),n.setXYZ(u+0,h.x,h.y,h.z),n.setXYZ(u+1,h.x,h.y,h.z),n.setXYZ(u+2,h.x,h.y,h.z);this.normalizeNormals(),n.needsUpdate=!0}}normalizeNormals(){let e=this.attributes.normal;for(let t=0,n=e.count;t<n;t++)Ht.fromBufferAttribute(e,t),Ht.normalize(),e.setXYZ(t,Ht.x,Ht.y,Ht.z)}toNonIndexed(){function e(a,l){let c=a.array,h=a.itemSize,d=a.normalized,u=new c.constructor(l.length*h),f=0,g=0;for(let x=0,m=l.length;x<m;x++){a.isInterleavedBufferAttribute?f=l[x]*a.data.stride+a.offset:f=l[x]*h;for(let p=0;p<h;p++)u[g++]=c[f++]}return new He(u,h,d)}if(this.index===null)return Ue("BufferGeometry.toNonIndexed(): BufferGeometry is already non-indexed."),this;let t=new i,n=this.index.array,s=this.attributes;for(let a in s){let l=s[a],c=e(l,n);t.setAttribute(a,c)}let r=this.morphAttributes;for(let a in r){let l=[],c=r[a];for(let h=0,d=c.length;h<d;h++){let u=c[h],f=e(u,n);l.push(f)}t.morphAttributes[a]=l}t.morphTargetsRelative=this.morphTargetsRelative;let o=this.groups;for(let a=0,l=o.length;a<l;a++){let c=o[a];t.addGroup(c.start,c.count,c.materialIndex)}return t}toJSON(){let e={metadata:{version:4.7,type:"BufferGeometry",generator:"BufferGeometry.toJSON"}};if(e.uuid=this.uuid,e.type=this.parameters!==void 0&&this._transformed===!0?"BufferGeometry":this.type,e.name=this.name,Object.keys(this.userData).length>0&&(e.userData=this.userData),this.parameters!==void 0&&this._transformed!==!0){let l=this.parameters;for(let c in l)l[c]!==void 0&&(e[c]=l[c]);return e}e.data={attributes:{}};let t=this.index;t!==null&&(e.data.index={type:t.array.constructor.name,array:Array.prototype.slice.call(t.array)});let n=this.attributes;for(let l in n){let c=n[l];e.data.attributes[l]=c.toJSON(e.data)}let s={},r=!1;for(let l in this.morphAttributes){let c=this.morphAttributes[l],h=[];for(let d=0,u=c.length;d<u;d++){let f=c[d];h.push(f.toJSON(e.data))}h.length>0&&(s[l]=h,r=!0)}r&&(e.data.morphAttributes=s,e.data.morphTargetsRelative=this.morphTargetsRelative);let o=this.groups;o.length>0&&(e.data.groups=JSON.parse(JSON.stringify(o)));let a=this.boundingSphere;return a!==null&&(e.data.boundingSphere=a.toJSON()),e}clone(){return new this.constructor().copy(this)}copy(e){this.index=null,this.attributes={},this.morphAttributes={},this.groups=[],this.boundingBox=null,this.boundingSphere=null;let t={};this.name=e.name;let n=e.index;n!==null&&this.setIndex(n.clone());let s=e.attributes;for(let c in s){let h=s[c];this.setAttribute(c,h.clone(t))}let r=e.morphAttributes;for(let c in r){let h=[],d=r[c];for(let u=0,f=d.length;u<f;u++)h.push(d[u].clone(t));this.morphAttributes[c]=h}this.morphTargetsRelative=e.morphTargetsRelative;let o=e.groups;for(let c=0,h=o.length;c<h;c++){let d=o[c];this.addGroup(d.start,d.count,d.materialIndex)}let a=e.boundingBox;a!==null&&(this.boundingBox=a.clone());let l=e.boundingSphere;return l!==null&&(this.boundingSphere=l.clone()),this.drawRange.start=e.drawRange.start,this.drawRange.count=e.drawRange.count,this.userData=e.userData,this._transformed=e._transformed,this}dispose(){this.dispatchEvent({type:"dispose"})}};var Bl=new P,f0=new P,p0=new ze,hi=class{constructor(e=new P(1,0,0),t=0){this.isPlane=!0,this.normal=e,this.constant=t}set(e,t){return this.normal.copy(e),this.constant=t,this}setComponents(e,t,n,s){return this.normal.set(e,t,n),this.constant=s,this}setFromNormalAndCoplanarPoint(e,t){return this.normal.copy(e),this.constant=-t.dot(this.normal),this}setFromCoplanarPoints(e,t,n){let s=Bl.subVectors(n,t).cross(f0.subVectors(e,t)).normalize();return this.setFromNormalAndCoplanarPoint(s,e),this}copy(e){return this.normal.copy(e.normal),this.constant=e.constant,this}normalize(){let e=1/this.normal.length();return this.normal.multiplyScalar(e),this.constant*=e,this}negate(){return this.constant*=-1,this.normal.negate(),this}distanceToPoint(e){return this.normal.dot(e)+this.constant}distanceToSphere(e){return this.distanceToPoint(e.center)-e.radius}projectPoint(e,t){return t.copy(e).addScaledVector(this.normal,-this.distanceToPoint(e))}intersectLine(e,t,n=!0){let s=e.delta(Bl),r=this.normal.dot(s);if(r===0)return this.distanceToPoint(e.start)===0?t.copy(e.start):null;let o=-(e.start.dot(this.normal)+this.constant)/r;return n===!0&&(o<0||o>1)?null:t.copy(e.start).addScaledVector(s,o)}intersectsLine(e){let t=this.distanceToPoint(e.start),n=this.distanceToPoint(e.end);return t<0&&n>0||n<0&&t>0}intersectsBox(e){return e.intersectsPlane(this)}intersectsSphere(e){return e.intersectsPlane(this)}coplanarPoint(e){return e.copy(this.normal).multiplyScalar(-this.constant)}applyMatrix4(e,t){let n=t||p0.getNormalMatrix(e),s=this.coplanarPoint(Bl).applyMatrix4(e),r=this.normal.applyMatrix3(n).normalize();return this.constant=-s.dot(r),this}translate(e){return this.constant-=e.dot(this.normal),this}equals(e){return e.normal.equals(this.normal)&&e.constant===this.constant}clone(){return new this.constructor().copy(this)}toJSON(){return{normal:this.normal.toArray(),constant:this.constant}}fromJSON(e){return this.normal.fromArray(e.normal),this.constant=e.constant,this}},m0=0,un=class extends Hi{constructor(){super(),this.isMaterial=!0,Object.defineProperty(this,"id",{value:m0++}),this.uuid=Js(),this.name="",this.type="Material",this.blending=Zs,this.side=Yi,this.vertexColors=!1,this.opacity=1,this.transparent=!1,this.alphaHash=!1,this.blendSrc=rc,this.blendDst=oc,this.blendEquation=ls,this.blendSrcAlpha=null,this.blendDstAlpha=null,this.blendEquationAlpha=null,this.blendColor=new L(0,0,0),this.blendAlpha=0,this.depthFunc=Ps,this.depthTest=!0,this.depthWrite=!0,this.stencilWriteMask=255,this.stencilFunc=$r,this.stencilRef=0,this.stencilFuncMask=255,this.stencilFail=an,this.stencilZFail=an,this.stencilZPass=an,this.stencilWrite=!1,this.clippingPlanes=null,this.clipIntersection=!1,this.clipShadows=!1,this.shadowSide=null,this.colorWrite=!0,this.precision=null,this.polygonOffset=!1,this.polygonOffsetFactor=0,this.polygonOffsetUnits=0,this.dithering=!1,this.alphaToCoverage=!1,this.premultipliedAlpha=!1,this.forceSinglePass=!1,this.allowOverride=!0,this.visible=!0,this.toneMapped=!0,this.userData={},this.version=0,this._alphaTest=0}get alphaTest(){return this._alphaTest}set alphaTest(e){this._alphaTest>0!=e>0&&this.version++,this._alphaTest=e}onBeforeRender(){}onBeforeCompile(){}customProgramCacheKey(){return this.onBeforeCompile.toString()}setValues(e){if(e!==void 0)for(let t in e){let n=e[t];if(n===void 0){Ue(`Material: parameter '${t}' has value of undefined.`);continue}let s=this[t];if(s===void 0){Ue(`Material: '${t}' is not a property of THREE.${this.type}.`);continue}s&&s.isColor?s.set(n):s&&s.isVector2&&n&&n.isVector2||s&&s.isEuler&&n&&n.isEuler||s&&s.isVector3&&n&&n.isVector3?s.copy(n):this[t]=n}}toJSON(e){let t=e===void 0||typeof e=="string";t&&(e={textures:{},images:{}});let n={metadata:{version:4.7,type:"Material",generator:"Material.toJSON"}};n.uuid=this.uuid,n.type=this.type,n.blending=this.blending,n.side=this.side,n.shadowSide=this.shadowSide,n.vertexColors=this.vertexColors,n.opacity=this.opacity,n.transparent=this.transparent,n.blendSrc=this.blendSrc,n.blendDst=this.blendDst,n.blendEquation=this.blendEquation,n.blendSrcAlpha=this.blendSrcAlpha,n.blendDstAlpha=this.blendDstAlpha,n.blendEquationAlpha=this.blendEquationAlpha,n.blendColor=this.blendColor.getHex(),n.blendAlpha=this.blendAlpha,n.depthFunc=this.depthFunc,n.depthTest=this.depthTest,n.depthWrite=this.depthWrite,n.colorWrite=this.colorWrite,n.clipIntersection=this.clipIntersection,n.clipShadows=this.clipShadows,n.stencilWriteMask=this.stencilWriteMask,n.stencilFunc=this.stencilFunc,n.stencilRef=this.stencilRef,n.stencilFuncMask=this.stencilFuncMask,n.stencilFail=this.stencilFail,n.stencilZFail=this.stencilZFail,n.stencilZPass=this.stencilZPass,n.stencilWrite=this.stencilWrite,n.polygonOffset=this.polygonOffset,n.polygonOffsetFactor=this.polygonOffsetFactor,n.polygonOffsetUnits=this.polygonOffsetUnits,n.dithering=this.dithering,n.alphaTest=this.alphaTest,n.alphaHash=this.alphaHash,n.alphaToCoverage=this.alphaToCoverage,n.premultipliedAlpha=this.premultipliedAlpha,n.forceSinglePass=this.forceSinglePass,n.allowOverride=this.allowOverride,n.visible=this.visible,n.toneMapped=this.toneMapped,n.name=this.name,this.color&&this.color.isColor&&(n.color=this.color.getHex()),this.roughness!==void 0&&(n.roughness=this.roughness),this.metalness!==void 0&&(n.metalness=this.metalness),this.sheen!==void 0&&(n.sheen=this.sheen),this.sheenColor&&this.sheenColor.isColor&&(n.sheenColor=this.sheenColor.getHex()),this.sheenRoughness!==void 0&&(n.sheenRoughness=this.sheenRoughness),this.emissive&&this.emissive.isColor&&(n.emissive=this.emissive.getHex()),this.emissiveIntensity!==void 0&&(n.emissiveIntensity=this.emissiveIntensity),this.specular&&this.specular.isColor&&(n.specular=this.specular.getHex()),this.specularIntensity!==void 0&&(n.specularIntensity=this.specularIntensity),this.specularColor&&this.specularColor.isColor&&(n.specularColor=this.specularColor.getHex()),this.shininess!==void 0&&(n.shininess=this.shininess),this.clearcoat!==void 0&&(n.clearcoat=this.clearcoat),this.clearcoatRoughness!==void 0&&(n.clearcoatRoughness=this.clearcoatRoughness),this.diffuseRoughness!==void 0&&(n.diffuseRoughness=this.diffuseRoughness),this.diffuseRoughnessMap&&this.diffuseRoughnessMap.isTexture&&(n.diffuseRoughnessMap=this.diffuseRoughnessMap.toJSON(e).uuid),this.clearcoatMap&&this.clearcoatMap.isTexture&&(n.clearcoatMap=this.clearcoatMap.toJSON(e).uuid),this.clearcoatRoughnessMap&&this.clearcoatRoughnessMap.isTexture&&(n.clearcoatRoughnessMap=this.clearcoatRoughnessMap.toJSON(e).uuid),this.clearcoatNormalMap&&this.clearcoatNormalMap.isTexture&&(n.clearcoatNormalMap=this.clearcoatNormalMap.toJSON(e).uuid,n.clearcoatNormalScale=this.clearcoatNormalScale.toArray()),this.sheenColorMap&&this.sheenColorMap.isTexture&&(n.sheenColorMap=this.sheenColorMap.toJSON(e).uuid),this.sheenRoughnessMap&&this.sheenRoughnessMap.isTexture&&(n.sheenRoughnessMap=this.sheenRoughnessMap.toJSON(e).uuid),this.dispersion!==void 0&&(n.dispersion=this.dispersion),this.retroreflectivity!==void 0&&(n.retroreflectivity=this.retroreflectivity),this.iridescence!==void 0&&(n.iridescence=this.iridescence),this.iridescenceIOR!==void 0&&(n.iridescenceIOR=this.iridescenceIOR),this.iridescenceThicknessMinimum!==void 0&&(n.iridescenceThicknessMinimum=this.iridescenceThicknessMinimum),this.iridescenceThicknessMaximum!==void 0&&(n.iridescenceThicknessMaximum=this.iridescenceThicknessMaximum),this.iridescenceMap&&this.iridescenceMap.isTexture&&(n.iridescenceMap=this.iridescenceMap.toJSON(e).uuid),this.iridescenceThicknessMap&&this.iridescenceThicknessMap.isTexture&&(n.iridescenceThicknessMap=this.iridescenceThicknessMap.toJSON(e).uuid),this.anisotropy!==void 0&&(n.anisotropy=this.anisotropy),this.anisotropyRotation!==void 0&&(n.anisotropyRotation=this.anisotropyRotation),this.anisotropyMap&&this.anisotropyMap.isTexture&&(n.anisotropyMap=this.anisotropyMap.toJSON(e).uuid),this.map&&this.map.isTexture&&(n.map=this.map.toJSON(e).uuid),this.matcap&&this.matcap.isTexture&&(n.matcap=this.matcap.toJSON(e).uuid),this.alphaMap&&this.alphaMap.isTexture&&(n.alphaMap=this.alphaMap.toJSON(e).uuid),this.lightMap&&this.lightMap.isTexture&&(n.lightMap=this.lightMap.toJSON(e).uuid,n.lightMapIntensity=this.lightMapIntensity),this.aoMap&&this.aoMap.isTexture&&(n.aoMap=this.aoMap.toJSON(e).uuid,n.aoMapIntensity=this.aoMapIntensity),this.bumpMap&&this.bumpMap.isTexture&&(n.bumpMap=this.bumpMap.toJSON(e).uuid,n.bumpScale=this.bumpScale),this.normalMap&&this.normalMap.isTexture&&(n.normalMap=this.normalMap.toJSON(e).uuid,n.normalMapType=this.normalMapType,n.normalScale=this.normalScale.toArray()),this.displacementMap&&this.displacementMap.isTexture&&(n.displacementMap=this.displacementMap.toJSON(e).uuid,n.displacementScale=this.displacementScale,n.displacementBias=this.displacementBias),this.roughnessMap&&this.roughnessMap.isTexture&&(n.roughnessMap=this.roughnessMap.toJSON(e).uuid),this.metalnessMap&&this.metalnessMap.isTexture&&(n.metalnessMap=this.metalnessMap.toJSON(e).uuid),this.emissiveMap&&this.emissiveMap.isTexture&&(n.emissiveMap=this.emissiveMap.toJSON(e).uuid),this.specularMap&&this.specularMap.isTexture&&(n.specularMap=this.specularMap.toJSON(e).uuid),this.specularIntensityMap&&this.specularIntensityMap.isTexture&&(n.specularIntensityMap=this.specularIntensityMap.toJSON(e).uuid),this.specularColorMap&&this.specularColorMap.isTexture&&(n.specularColorMap=this.specularColorMap.toJSON(e).uuid),this.envMap&&this.envMap.isTexture&&(n.envMap=this.envMap.toJSON(e).uuid,this.combine!==void 0&&(n.combine=this.combine)),this.envMapRotation!==void 0&&(n.envMapRotation=this.envMapRotation.toArray()),this.envMapIntensity!==void 0&&(n.envMapIntensity=this.envMapIntensity),this.reflectivity!==void 0&&(n.reflectivity=this.reflectivity),this.refractionRatio!==void 0&&(n.refractionRatio=this.refractionRatio),this.gradientMap&&this.gradientMap.isTexture&&(n.gradientMap=this.gradientMap.toJSON(e).uuid),this.transmission!==void 0&&(n.transmission=this.transmission),this.transmissionMap&&this.transmissionMap.isTexture&&(n.transmissionMap=this.transmissionMap.toJSON(e).uuid),this.thickness!==void 0&&(n.thickness=this.thickness),this.thicknessMap&&this.thicknessMap.isTexture&&(n.thicknessMap=this.thicknessMap.toJSON(e).uuid),this.attenuationDistance!==void 0&&(n.attenuationDistance=this.attenuationDistance),this.attenuationColor!==void 0&&(n.attenuationColor=this.attenuationColor.getHex()),this.size!==void 0&&(n.size=this.size),this.sizeAttenuation!==void 0&&(n.sizeAttenuation=this.sizeAttenuation),Array.isArray(this.clippingPlanes)&&this.clippingPlanes.length>0&&(n.clippingPlanes=this.clippingPlanes.map(r=>r.toJSON())),this.rotation!==void 0&&(n.rotation=this.rotation),this.depthPacking!==void 0&&(n.depthPacking=this.depthPacking),this.linewidth!==void 0&&(n.linewidth=this.linewidth),this.linecap!==void 0&&(n.linecap=this.linecap),this.linejoin!==void 0&&(n.linejoin=this.linejoin),this.dashSize!==void 0&&(n.dashSize=this.dashSize),this.gapSize!==void 0&&(n.gapSize=this.gapSize),this.scale!==void 0&&(n.scale=this.scale),this.wireframe!==void 0&&(n.wireframe=this.wireframe),this.wireframeLinewidth!==void 0&&(n.wireframeLinewidth=this.wireframeLinewidth),this.wireframeLinecap!==void 0&&(n.wireframeLinecap=this.wireframeLinecap),this.wireframeLinejoin!==void 0&&(n.wireframeLinejoin=this.wireframeLinejoin),this.flatShading!==void 0&&(n.flatShading=this.flatShading),this.fog!==void 0&&(n.fog=this.fog),Object.keys(this.userData).length>0&&(n.userData=this.userData);function s(r){let o=[];for(let a in r){let l=r[a];delete l.metadata,o.push(l)}return o}if(t){let r=s(e.textures),o=s(e.images);r.length>0&&(n.textures=r),o.length>0&&(n.images=o)}return n}fromJSON(e,t){if(e.uuid!==void 0&&(this.uuid=e.uuid),e.name!==void 0&&(this.name=e.name),e.color!==void 0&&this.color!==void 0&&this.color.setHex(e.color),e.roughness!==void 0&&(this.roughness=e.roughness),e.metalness!==void 0&&(this.metalness=e.metalness),e.sheen!==void 0&&(this.sheen=e.sheen),e.sheenColor!==void 0&&(this.sheenColor=new L().setHex(e.sheenColor)),e.sheenRoughness!==void 0&&(this.sheenRoughness=e.sheenRoughness),e.emissive!==void 0&&this.emissive!==void 0&&this.emissive.setHex(e.emissive),e.specular!==void 0&&this.specular!==void 0&&this.specular.setHex(e.specular),e.specularIntensity!==void 0&&(this.specularIntensity=e.specularIntensity),e.specularColor!==void 0&&this.specularColor!==void 0&&this.specularColor.setHex(e.specularColor),e.shininess!==void 0&&(this.shininess=e.shininess),e.clearcoat!==void 0&&(this.clearcoat=e.clearcoat),e.clearcoatRoughness!==void 0&&(this.clearcoatRoughness=e.clearcoatRoughness),e.diffuseRoughness!==void 0&&(this.diffuseRoughness=e.diffuseRoughness),e.dispersion!==void 0&&(this.dispersion=e.dispersion),e.retroreflectivity!==void 0&&(this.retroreflectivity=e.retroreflectivity),e.iridescence!==void 0&&(this.iridescence=e.iridescence),e.iridescenceIOR!==void 0&&(this.iridescenceIOR=e.iridescenceIOR),e.iridescenceThicknessMinimum!==void 0&&(this.iridescenceThicknessMinimum=e.iridescenceThicknessMinimum),e.iridescenceThicknessMaximum!==void 0&&(this.iridescenceThicknessMaximum=e.iridescenceThicknessMaximum),e.iridescenceThicknessRange!==void 0&&(this.iridescenceThicknessMinimum=e.iridescenceThicknessRange[0],this.iridescenceThicknessMaximum=e.iridescenceThicknessRange[1]),e.transmission!==void 0&&(this.transmission=e.transmission),e.thickness!==void 0&&(this.thickness=e.thickness),e.attenuationDistance!==void 0&&(this.attenuationDistance=e.attenuationDistance),e.attenuationColor!==void 0&&this.attenuationColor!==void 0&&this.attenuationColor.setHex(e.attenuationColor),e.anisotropy!==void 0&&(this.anisotropy=e.anisotropy),e.anisotropyRotation!==void 0&&(this.anisotropyRotation=e.anisotropyRotation),e.fog!==void 0&&(this.fog=e.fog),e.flatShading!==void 0&&(this.flatShading=e.flatShading),e.blending!==void 0&&(this.blending=e.blending),e.combine!==void 0&&(this.combine=e.combine),e.side!==void 0&&(this.side=e.side),e.shadowSide!==void 0&&(this.shadowSide=e.shadowSide),e.opacity!==void 0&&(this.opacity=e.opacity),e.transparent!==void 0&&(this.transparent=e.transparent),e.alphaTest!==void 0&&(this.alphaTest=e.alphaTest),e.alphaHash!==void 0&&(this.alphaHash=e.alphaHash),e.depthFunc!==void 0&&(this.depthFunc=e.depthFunc),e.depthTest!==void 0&&(this.depthTest=e.depthTest),e.depthWrite!==void 0&&(this.depthWrite=e.depthWrite),e.colorWrite!==void 0&&(this.colorWrite=e.colorWrite),e.clippingPlanes!==void 0&&(this.clippingPlanes=e.clippingPlanes.map(n=>new hi().fromJSON(n))),e.clipIntersection!==void 0&&(this.clipIntersection=e.clipIntersection),e.clipShadows!==void 0&&(this.clipShadows=e.clipShadows),e.depthPacking!==void 0&&(this.depthPacking=e.depthPacking),e.blendSrc!==void 0&&(this.blendSrc=e.blendSrc),e.blendDst!==void 0&&(this.blendDst=e.blendDst),e.blendEquation!==void 0&&(this.blendEquation=e.blendEquation),e.blendSrcAlpha!==void 0&&(this.blendSrcAlpha=e.blendSrcAlpha),e.blendDstAlpha!==void 0&&(this.blendDstAlpha=e.blendDstAlpha),e.blendEquationAlpha!==void 0&&(this.blendEquationAlpha=e.blendEquationAlpha),e.blendColor!==void 0&&this.blendColor!==void 0&&this.blendColor.setHex(e.blendColor),e.blendAlpha!==void 0&&(this.blendAlpha=e.blendAlpha),e.stencilWriteMask!==void 0&&(this.stencilWriteMask=e.stencilWriteMask),e.stencilFunc!==void 0&&(this.stencilFunc=e.stencilFunc),e.stencilRef!==void 0&&(this.stencilRef=e.stencilRef),e.stencilFuncMask!==void 0&&(this.stencilFuncMask=e.stencilFuncMask),e.stencilFail!==void 0&&(this.stencilFail=e.stencilFail),e.stencilZFail!==void 0&&(this.stencilZFail=e.stencilZFail),e.stencilZPass!==void 0&&(this.stencilZPass=e.stencilZPass),e.stencilWrite!==void 0&&(this.stencilWrite=e.stencilWrite),e.wireframe!==void 0&&(this.wireframe=e.wireframe),e.wireframeLinewidth!==void 0&&(this.wireframeLinewidth=e.wireframeLinewidth),e.wireframeLinecap!==void 0&&(this.wireframeLinecap=e.wireframeLinecap),e.wireframeLinejoin!==void 0&&(this.wireframeLinejoin=e.wireframeLinejoin),e.rotation!==void 0&&(this.rotation=e.rotation),e.linewidth!==void 0&&(this.linewidth=e.linewidth),e.linecap!==void 0&&(this.linecap=e.linecap),e.linejoin!==void 0&&(this.linejoin=e.linejoin),e.dashSize!==void 0&&(this.dashSize=e.dashSize),e.gapSize!==void 0&&(this.gapSize=e.gapSize),e.scale!==void 0&&(this.scale=e.scale),e.polygonOffset!==void 0&&(this.polygonOffset=e.polygonOffset),e.polygonOffsetFactor!==void 0&&(this.polygonOffsetFactor=e.polygonOffsetFactor),e.polygonOffsetUnits!==void 0&&(this.polygonOffsetUnits=e.polygonOffsetUnits),e.dithering!==void 0&&(this.dithering=e.dithering),e.alphaToCoverage!==void 0&&(this.alphaToCoverage=e.alphaToCoverage),e.premultipliedAlpha!==void 0&&(this.premultipliedAlpha=e.premultipliedAlpha),e.forceSinglePass!==void 0&&(this.forceSinglePass=e.forceSinglePass),e.allowOverride!==void 0&&(this.allowOverride=e.allowOverride),e.visible!==void 0&&(this.visible=e.visible),e.toneMapped!==void 0&&(this.toneMapped=e.toneMapped),e.userData!==void 0&&(this.userData=e.userData),e.vertexColors!==void 0&&(typeof e.vertexColors=="number"?this.vertexColors=e.vertexColors>0:this.vertexColors=e.vertexColors),e.size!==void 0&&(this.size=e.size),e.sizeAttenuation!==void 0&&(this.sizeAttenuation=e.sizeAttenuation),e.map!==void 0&&(this.map=t[e.map]||null),e.matcap!==void 0&&(this.matcap=t[e.matcap]||null),e.alphaMap!==void 0&&(this.alphaMap=t[e.alphaMap]||null),e.bumpMap!==void 0&&(this.bumpMap=t[e.bumpMap]||null),e.bumpScale!==void 0&&(this.bumpScale=e.bumpScale),e.normalMap!==void 0&&(this.normalMap=t[e.normalMap]||null),e.normalMapType!==void 0&&(this.normalMapType=e.normalMapType),e.normalScale!==void 0){let n=e.normalScale;Array.isArray(n)===!1&&(n=[n,n]),this.normalScale=new oe().fromArray(n)}return e.displacementMap!==void 0&&(this.displacementMap=t[e.displacementMap]||null),e.displacementScale!==void 0&&(this.displacementScale=e.displacementScale),e.displacementBias!==void 0&&(this.displacementBias=e.displacementBias),e.roughnessMap!==void 0&&(this.roughnessMap=t[e.roughnessMap]||null),e.metalnessMap!==void 0&&(this.metalnessMap=t[e.metalnessMap]||null),e.emissiveMap!==void 0&&(this.emissiveMap=t[e.emissiveMap]||null),e.emissiveIntensity!==void 0&&(this.emissiveIntensity=e.emissiveIntensity),e.specularMap!==void 0&&(this.specularMap=t[e.specularMap]||null),e.specularIntensityMap!==void 0&&(this.specularIntensityMap=t[e.specularIntensityMap]||null),e.specularColorMap!==void 0&&(this.specularColorMap=t[e.specularColorMap]||null),e.envMap!==void 0&&(this.envMap=t[e.envMap]||null),e.envMapRotation!==void 0&&this.envMapRotation.fromArray(e.envMapRotation),e.envMapIntensity!==void 0&&(this.envMapIntensity=e.envMapIntensity),e.reflectivity!==void 0&&(this.reflectivity=e.reflectivity),e.refractionRatio!==void 0&&(this.refractionRatio=e.refractionRatio),e.lightMap!==void 0&&(this.lightMap=t[e.lightMap]||null),e.lightMapIntensity!==void 0&&(this.lightMapIntensity=e.lightMapIntensity),e.aoMap!==void 0&&(this.aoMap=t[e.aoMap]||null),e.aoMapIntensity!==void 0&&(this.aoMapIntensity=e.aoMapIntensity),e.gradientMap!==void 0&&(this.gradientMap=t[e.gradientMap]||null),e.clearcoatMap!==void 0&&(this.clearcoatMap=t[e.clearcoatMap]||null),e.clearcoatRoughnessMap!==void 0&&(this.clearcoatRoughnessMap=t[e.clearcoatRoughnessMap]||null),e.clearcoatNormalMap!==void 0&&(this.clearcoatNormalMap=t[e.clearcoatNormalMap]||null),e.clearcoatNormalScale!==void 0&&(this.clearcoatNormalScale=new oe().fromArray(e.clearcoatNormalScale)),e.diffuseRoughnessMap!==void 0&&(this.diffuseRoughnessMap=t[e.diffuseRoughnessMap]||null),e.iridescenceMap!==void 0&&(this.iridescenceMap=t[e.iridescenceMap]||null),e.iridescenceThicknessMap!==void 0&&(this.iridescenceThicknessMap=t[e.iridescenceThicknessMap]||null),e.transmissionMap!==void 0&&(this.transmissionMap=t[e.transmissionMap]||null),e.thicknessMap!==void 0&&(this.thicknessMap=t[e.thicknessMap]||null),e.anisotropyMap!==void 0&&(this.anisotropyMap=t[e.anisotropyMap]||null),e.sheenColorMap!==void 0&&(this.sheenColorMap=t[e.sheenColorMap]||null),e.sheenRoughnessMap!==void 0&&(this.sheenRoughnessMap=t[e.sheenRoughnessMap]||null),this}clone(){return new this.constructor().copy(this)}copy(e){this.name=e.name,this.blending=e.blending,this.side=e.side,this.vertexColors=e.vertexColors,this.opacity=e.opacity,this.transparent=e.transparent,this.blendSrc=e.blendSrc,this.blendDst=e.blendDst,this.blendEquation=e.blendEquation,this.blendSrcAlpha=e.blendSrcAlpha,this.blendDstAlpha=e.blendDstAlpha,this.blendEquationAlpha=e.blendEquationAlpha,this.blendColor.copy(e.blendColor),this.blendAlpha=e.blendAlpha,this.depthFunc=e.depthFunc,this.depthTest=e.depthTest,this.depthWrite=e.depthWrite,this.stencilWriteMask=e.stencilWriteMask,this.stencilFunc=e.stencilFunc,this.stencilRef=e.stencilRef,this.stencilFuncMask=e.stencilFuncMask,this.stencilFail=e.stencilFail,this.stencilZFail=e.stencilZFail,this.stencilZPass=e.stencilZPass,this.stencilWrite=e.stencilWrite;let t=e.clippingPlanes,n=null;if(t!==null){let s=t.length;n=new Array(s);for(let r=0;r!==s;++r)n[r]=t[r].clone()}return this.clippingPlanes=n,this.clipIntersection=e.clipIntersection,this.clipShadows=e.clipShadows,this.shadowSide=e.shadowSide,this.colorWrite=e.colorWrite,this.precision=e.precision,this.polygonOffset=e.polygonOffset,this.polygonOffsetFactor=e.polygonOffsetFactor,this.polygonOffsetUnits=e.polygonOffsetUnits,this.dithering=e.dithering,this.alphaTest=e.alphaTest,this.alphaHash=e.alphaHash,this.alphaToCoverage=e.alphaToCoverage,this.premultipliedAlpha=e.premultipliedAlpha,this.forceSinglePass=e.forceSinglePass,this.allowOverride=e.allowOverride,this.visible=e.visible,this.toneMapped=e.toneMapped,this.userData=JSON.parse(JSON.stringify(e.userData)),this}dispose(){this.dispatchEvent({type:"dispose"})}set needsUpdate(e){e===!0&&this.version++}};var rn=new P,Hl=new P,vo=new P,xo=new P,dn=class{constructor(e=new P,t=new P(0,0,-1)){this.origin=e,this.direction=t}set(e,t){return this.origin.copy(e),this.direction.copy(t),this}copy(e){return this.origin.copy(e.origin),this.direction.copy(e.direction),this}at(e,t){return t.copy(this.origin).addScaledVector(this.direction,e)}lookAt(e){return this.direction.copy(e).sub(this.origin).normalize(),this}recast(e){return this.origin.copy(this.at(e,rn)),this}closestPointToPoint(e,t){t.subVectors(e,this.origin);let n=t.dot(this.direction);return n<0?t.copy(this.origin):t.copy(this.origin).addScaledVector(this.direction,n)}distanceToPoint(e){return Math.sqrt(this.distanceSqToPoint(e))}distanceSqToPoint(e){let t=rn.subVectors(e,this.origin).dot(this.direction);return t<0?this.origin.distanceToSquared(e):(rn.copy(this.origin).addScaledVector(this.direction,t),rn.distanceToSquared(e))}distanceSqToSegment(e,t,n,s){Hl.copy(e).add(t).multiplyScalar(.5),vo.copy(t).sub(e).normalize(),xo.copy(this.origin).sub(Hl);let r=e.distanceTo(t)*.5,o=-this.direction.dot(vo),a=xo.dot(this.direction),l=-xo.dot(vo),c=xo.lengthSq(),h=Math.abs(1-o*o),d,u,f,g;if(h>0)if(d=o*l-a,u=o*a-l,g=r*h,d>=0)if(u>=-g)if(u<=g){let x=1/h;d*=x,u*=x,f=d*(d+o*u+2*a)+u*(o*d+u+2*l)+c}else u=r,d=Math.max(0,-(o*u+a)),f=-d*d+u*(u+2*l)+c;else u=-r,d=Math.max(0,-(o*u+a)),f=-d*d+u*(u+2*l)+c;else u<=-g?(d=Math.max(0,-(-o*r+a)),u=d>0?-r:Math.min(Math.max(-r,-l),r),f=-d*d+u*(u+2*l)+c):u<=g?(d=0,u=Math.min(Math.max(-r,-l),r),f=u*(u+2*l)+c):(d=Math.max(0,-(o*r+a)),u=d>0?r:Math.min(Math.max(-r,-l),r),f=-d*d+u*(u+2*l)+c);else u=o>0?-r:r,d=Math.max(0,-(o*u+a)),f=-d*d+u*(u+2*l)+c;return n&&n.copy(this.origin).addScaledVector(this.direction,d),s&&s.copy(Hl).addScaledVector(vo,u),f}intersectSphere(e,t){if(e.radius<0)return null;rn.subVectors(e.center,this.origin);let n=rn.dot(this.direction),s=rn.dot(rn)-n*n,r=e.radius*e.radius;if(s>r)return null;let o=Math.sqrt(r-s),a=n-o,l=n+o;return l<0?null:a<0?this.at(l,t):this.at(a,t)}intersectsSphere(e){return e.radius<0?!1:this.distanceSqToPoint(e.center)<=e.radius*e.radius}distanceToPlane(e){let t=e.normal.dot(this.direction);if(t===0)return e.distanceToPoint(this.origin)===0?0:null;let n=-(this.origin.dot(e.normal)+e.constant)/t;return n>=0?n:null}intersectPlane(e,t){let n=this.distanceToPlane(e);return n===null?null:this.at(n,t)}intersectsPlane(e){let t=e.distanceToPoint(this.origin);return t===0||e.normal.dot(this.direction)*t<0}intersectBox(e,t){let n,s,r,o,a,l,c=1/this.direction.x,h=1/this.direction.y,d=1/this.direction.z,u=this.origin;return c>=0?(n=(e.min.x-u.x)*c,s=(e.max.x-u.x)*c):(n=(e.max.x-u.x)*c,s=(e.min.x-u.x)*c),h>=0?(r=(e.min.y-u.y)*h,o=(e.max.y-u.y)*h):(r=(e.max.y-u.y)*h,o=(e.min.y-u.y)*h),n>o||r>s||((r>n||isNaN(n))&&(n=r),(o<s||isNaN(s))&&(s=o),d>=0?(a=(e.min.z-u.z)*d,l=(e.max.z-u.z)*d):(a=(e.max.z-u.z)*d,l=(e.min.z-u.z)*d),n>l||a>s)||((a>n||n!==n)&&(n=a),(l<s||s!==s)&&(s=l),s<0)?null:this.at(n>=0?n:s,t)}intersectsBox(e){return this.intersectBox(e,rn)!==null}intersectTriangle(e,t,n,s,r){let o=this.origin,a=this.direction,l=a.x,c=a.y,h=a.z,d=e.x-o.x,u=e.y-o.y,f=e.z-o.z,g=t.x-o.x,x=t.y-o.y,m=t.z-o.z,p=n.x-o.x,y=n.y-o.y,E=n.z-o.z,_=Math.abs(l),T=Math.abs(c),w=Math.abs(h),v,S,I,R,U,F,O,C,k,X,H,te;if(_>=T&&_>=w?(I=l,F=d,k=g,te=p,l>=0?(v=c,S=h,R=u,U=f,O=x,C=m,X=y,H=E):(v=h,S=c,R=f,U=u,O=m,C=x,X=E,H=y)):T>=w?(I=c,F=u,k=x,te=y,c>=0?(v=h,S=l,R=f,U=d,O=m,C=g,X=E,H=p):(v=l,S=h,R=d,U=f,O=g,C=m,X=p,H=E)):(I=h,F=f,k=m,te=E,h>=0?(v=l,S=c,R=d,U=u,O=g,C=x,X=p,H=y):(v=c,S=l,R=u,U=d,O=x,C=g,X=y,H=p)),I===0)return null;let q=v/I,J=S/I,ie=1/I,Se=R-q*F,Re=U-J*F,Z=O-q*k,ae=C-J*k,xe=X-q*te,ye=H-J*te,se=xe*ae-ye*Z,we=Se*ye-Re*xe,ke=Z*Re-ae*Se;if(s){if(se<0||we<0||ke<0)return null}else if((se<0||we<0||ke<0)&&(se>0||we>0||ke>0))return null;let De=se+we+ke;if(De===0)return null;let tt=ie*(se*F+we*k+ke*te);return(De>0?tt<0:tt>0)?null:this.at(tt/De,r)}applyMatrix4(e){return this.origin.applyMatrix4(e),this.direction.transformDirection(e),this}equals(e){return e.origin.equals(this.origin)&&e.direction.equals(this.direction)}clone(){return new this.constructor().copy(this)}},In=class extends un{constructor(e){super(),this.isMeshBasicMaterial=!0,this.type="MeshBasicMaterial",this.color=new L(16777215),this.map=null,this.lightMap=null,this.lightMapIntensity=1,this.aoMap=null,this.aoMapIntensity=1,this.specularMap=null,this.alphaMap=null,this.envMap=null,this.envMapRotation=new An,this.combine=ac,this.reflectivity=1,this.refractionRatio=.98,this.wireframe=!1,this.wireframeLinewidth=1,this.wireframeLinecap="round",this.wireframeLinejoin="round",this.fog=!0,this.setValues(e)}copy(e){return super.copy(e),this.color.copy(e.color),this.map=e.map,this.lightMap=e.lightMap,this.lightMapIntensity=e.lightMapIntensity,this.aoMap=e.aoMap,this.aoMapIntensity=e.aoMapIntensity,this.specularMap=e.specularMap,this.alphaMap=e.alphaMap,this.envMap=e.envMap,this.envMapRotation.copy(e.envMapRotation),this.combine=e.combine,this.reflectivity=e.reflectivity,this.refractionRatio=e.refractionRatio,this.wireframe=e.wireframe,this.wireframeLinewidth=e.wireframeLinewidth,this.wireframeLinecap=e.wireframeLinecap,this.wireframeLinejoin=e.wireframeLinejoin,this.fog=e.fog,this}},au=new rt,is=new dn,yo=new Pn,lu=new P,_o=new P,Mo=new P,So=new P,Vl=new P,bo=new P,cu=new P,wo=new P,Xe=class extends Yt{constructor(e=new ut,t=new In){super(),this.isMesh=!0,this.type="Mesh",this.geometry=e,this.material=t,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.count=1,this.updateMorphTargets()}copy(e,t){return super.copy(e,t),e.morphTargetInfluences!==void 0?this.morphTargetInfluences=e.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,e.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},e.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(e.material)?e.material.slice():e.material,this.geometry=e.geometry,this}updateMorphTargets(){let t=this.geometry.morphAttributes,n=Object.keys(t);if(n.length>0){let s=t[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,o=s.length;r<o;r++){let a=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[a]=r}}}}getVertexPosition(e,t){let n=this.geometry,s=n.attributes.position,r=n.morphAttributes.position,o=n.morphTargetsRelative;t.fromBufferAttribute(s,e);let a=this.morphTargetInfluences;if(r&&a){bo.set(0,0,0);for(let l=0,c=r.length;l<c;l++){let h=a[l],d=r[l];h!==0&&(Vl.fromBufferAttribute(d,e),o?bo.addScaledVector(Vl,h):bo.addScaledVector(Vl.sub(t),h))}t.add(bo)}return t}intersectsFrustum(e){return e.intersectsObject(this)}raycast(e,t){let n=this.geometry,s=this.material,r=this.matrixWorld;s!==void 0&&(n.boundingSphere===null&&n.computeBoundingSphere(),yo.copy(n.boundingSphere),yo.applyMatrix4(r),is.copy(e.ray).recast(e.near),!(yo.containsPoint(is.origin)===!1&&(is.intersectSphere(yo,lu)===null||is.origin.distanceToSquared(lu)>(e.far-e.near)**2))&&(au.copy(r).invert(),is.copy(e.ray).applyMatrix4(au),!(n.boundingBox!==null&&is.intersectsBox(n.boundingBox)===!1)&&this._computeIntersections(e,t,is)))}_computeIntersections(e,t,n){let s,r=this.geometry,o=this.material,a=r.index,l=r.attributes.position,c=r.attributes.uv,h=r.attributes.uv1,d=r.attributes.normal,u=r.groups,f=r.drawRange;if(a!==null)if(Array.isArray(o))for(let g=0,x=u.length;g<x;g++){let m=u[g],p=o[m.materialIndex],y=Math.max(m.start,f.start),E=Math.min(a.count,Math.min(m.start+m.count,f.start+f.count));for(let _=y,T=E;_<T;_+=3){let w=a.getX(_),v=a.getX(_+1),S=a.getX(_+2);s=To(this,p,e,n,c,h,d,w,v,S),s&&(s.faceIndex=Math.floor(_/3),s.face.materialIndex=m.materialIndex,t.push(s))}}else{let g=Math.max(0,f.start),x=Math.min(a.count,f.start+f.count);for(let m=g,p=x;m<p;m+=3){let y=a.getX(m),E=a.getX(m+1),_=a.getX(m+2);s=To(this,o,e,n,c,h,d,y,E,_),s&&(s.faceIndex=Math.floor(m/3),t.push(s))}}else if(l!==void 0)if(Array.isArray(o))for(let g=0,x=u.length;g<x;g++){let m=u[g],p=o[m.materialIndex],y=Math.max(m.start,f.start),E=Math.min(l.count,Math.min(m.start+m.count,f.start+f.count));for(let _=y,T=E;_<T;_+=3){let w=_,v=_+1,S=_+2;s=To(this,p,e,n,c,h,d,w,v,S),s&&(s.faceIndex=Math.floor(_/3),s.face.materialIndex=m.materialIndex,t.push(s))}}else{let g=Math.max(0,f.start),x=Math.min(l.count,f.start+f.count);for(let m=g,p=x;m<p;m+=3){let y=m,E=m+1,_=m+2;s=To(this,o,e,n,c,h,d,y,E,_),s&&(s.faceIndex=Math.floor(m/3),t.push(s))}}}};function g0(i,e,t,n,s,r,o,a){let l;if(e.side===Zt?l=n.intersectTriangle(o,r,s,!0,a):l=n.intersectTriangle(s,r,o,e.side===Yi,a),l===null)return null;wo.copy(a),wo.applyMatrix4(i.matrixWorld);let c=t.ray.origin.distanceTo(wo);return c<t.near||c>t.far?null:{distance:c,point:wo.clone(),object:i}}function To(i,e,t,n,s,r,o,a,l,c){i.getVertexPosition(a,_o),i.getVertexPosition(l,Mo),i.getVertexPosition(c,So);let h=g0(i,e,t,n,_o,Mo,So,cu);if(h){let d=new P;on.getBarycoord(cu,_o,Mo,So,d),s&&(h.uv=on.getInterpolatedAttribute(s,a,l,c,d,new oe)),r&&(h.uv1=on.getInterpolatedAttribute(r,a,l,c,d,new oe)),o&&(h.normal=on.getInterpolatedAttribute(o,a,l,c,d,new P),h.normal.dot(n.direction)>0&&h.normal.multiplyScalar(-1));let u={a,b:l,c,normal:new P,materialIndex:0};on.getNormal(_o,Mo,So,u.normal),h.face=u,h.barycoord=d}return h}var Bs=class extends Gt{constructor(e=null,t=1,n=1,s,r,o,a,l,c=Pt,h=Pt,d,u){super(null,o,a,l,c,h,s,r,d,u),this.isDataTexture=!0,this.image={data:e,width:t,height:n},this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1}};var Dn=class extends He{constructor(e,t,n,s=1){super(e,t,n),this.isInstancedBufferAttribute=!0,this.meshPerAttribute=s}copy(e){return super.copy(e),this.meshPerAttribute=e.meshPerAttribute,this}toJSON(){let e=super.toJSON();return e.meshPerAttribute=this.meshPerAttribute,e.isInstancedBufferAttribute=!0,e}};var ns=new Pn,v0=new oe(.5,.5),Eo=new P,Ln=class{constructor(e=new hi,t=new hi,n=new hi,s=new hi,r=new hi,o=new hi){this.planes=[e,t,n,s,r,o]}set(e,t,n,s,r,o){let a=this.planes;return a[0].copy(e),a[1].copy(t),a[2].copy(n),a[3].copy(s),a[4].copy(r),a[5].copy(o),this}copy(e){let t=this.planes;for(let n=0;n<6;n++)t[n].copy(e.planes[n]);return this}setFromProjectionMatrix(e,t=Ui,n=!1){let s=this.planes,r=e.elements,o=r[0],a=r[1],l=r[2],c=r[3],h=r[4],d=r[5],u=r[6],f=r[7],g=r[8],x=r[9],m=r[10],p=r[11],y=r[12],E=r[13],_=r[14],T=r[15];if(s[0].setComponents(c-o,f-h,p-g,T-y).normalize(),s[1].setComponents(c+o,f+h,p+g,T+y).normalize(),s[2].setComponents(c+a,f+d,p+x,T+E).normalize(),s[3].setComponents(c-a,f-d,p-x,T-E).normalize(),n)s[4].setComponents(l,u,m,_).normalize(),s[5].setComponents(c-l,f-u,p-m,T-_).normalize();else if(s[4].setComponents(c-l,f-u,p-m,T-_).normalize(),t===Ui)s[5].setComponents(c+l,f+u,p+m,T+_).normalize();else if(t===Us)s[5].setComponents(l,u,m,_).normalize();else throw new Error("THREE.Frustum.setFromProjectionMatrix(): Invalid coordinate system: "+t);return this}intersectsObject(e){if(e.boundingSphere!==void 0)e.boundingSphere===null&&e.computeBoundingSphere(),ns.copy(e.boundingSphere).applyMatrix4(e.matrixWorld);else{let t=e.geometry;t.boundingSphere===null&&t.computeBoundingSphere(),ns.copy(t.boundingSphere).applyMatrix4(e.matrixWorld)}return this.intersectsSphere(ns)}intersectsSprite(e){ns.center.set(0,0,0);let t=v0.distanceTo(e.center);return ns.radius=.7071067811865476+t,ns.applyMatrix4(e.matrixWorld),this.intersectsSphere(ns)}intersectsSphere(e){let t=this.planes,n=e.center,s=-e.radius;for(let r=0;r<6;r++)if(t[r].distanceToPoint(n)<s)return!1;return!0}intersectsBox(e){let t=this.planes;for(let n=0;n<6;n++){let s=t[n];if(Eo.x=s.normal.x>0?e.max.x:e.min.x,Eo.y=s.normal.y>0?e.max.y:e.min.y,Eo.z=s.normal.z>0?e.max.z:e.min.z,s.distanceToPoint(Eo)<0)return!1}return!0}containsPoint(e){let t=this.planes;for(let n=0;n<6;n++)if(t[n].distanceToPoint(e)<0)return!1;return!0}clone(){return new this.constructor().copy(this)}},hu=new rt,Yo=class i{constructor(){this.coordinateSystem=Ui,this._frustums=[],this._count=0}setFromArrayCamera(e){let t=e.cameras,n=this._frustums;for(let s=0;s<t.length;s++){let r=t[s];hu.multiplyMatrices(r.projectionMatrix,r.matrixWorldInverse),n[s]===void 0&&(n[s]=new Ln),n[s].setFromProjectionMatrix(hu,r.coordinateSystem,r.reversedDepth)}return this._count=t.length,this}getFrustum(e){return this._frustums[e]}intersectsObject(e){let t=this._frustums;for(let n=0;n<this._count;n++)if(t[n].intersectsObject(e))return!0;return!1}intersectsSprite(e){let t=this._frustums;for(let n=0;n<this._count;n++)if(t[n].intersectsSprite(e))return!0;return!1}intersectsSphere(e){let t=this._frustums;for(let n=0;n<this._count;n++)if(t[n].intersectsSphere(e))return!0;return!1}intersectsBox(e){let t=this._frustums;for(let n=0;n<this._count;n++)if(t[n].intersectsBox(e))return!0;return!1}containsPoint(e){let t=this._frustums;for(let n=0;n<this._count;n++)if(t[n].containsPoint(e))return!0;return!1}copy(e){this.coordinateSystem=e.coordinateSystem;let t=this._frustums,n=e._frustums;for(let s=0;s<e._count;s++)t[s]===void 0&&(t[s]=new Ln),t[s].copy(n[s]);return this._count=e._count,this}clone(){return new i().copy(this)}};var Zo=class extends un{constructor(e){super(),this.isLineBasicMaterial=!0,this.type="LineBasicMaterial",this.color=new L(16777215),this.map=null,this.linewidth=1,this.linecap="round",this.linejoin="round",this.fog=!0,this.setValues(e)}copy(e){return super.copy(e),this.color.copy(e.color),this.map=e.map,this.linewidth=e.linewidth,this.linecap=e.linecap,this.linejoin=e.linejoin,this.fog=e.fog,this}},Ko=new P,jo=new P,uu=new rt,fr=new dn,Ao=new Pn,Gl=new P,du=new P,$o=class extends Yt{constructor(e=new ut,t=new Zo){super(),this.isLine=!0,this.type="Line",this.geometry=e,this.material=t,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.updateMorphTargets()}copy(e,t){return super.copy(e,t),e.morphTargetInfluences!==void 0?this.morphTargetInfluences=e.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,e.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},e.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(e.material)?e.material.slice():e.material,this.geometry=e.geometry,this}computeLineDistances(){let e=this.geometry;if(e.index===null){let t=e.attributes.position,n=[0];for(let s=1,r=t.count;s<r;s++)Ko.fromBufferAttribute(t,s-1),jo.fromBufferAttribute(t,s),n[s]=n[s-1],n[s]+=Ko.distanceTo(jo);e.setAttribute("lineDistance",new Ke(n,1))}else Ue("Line.computeLineDistances(): Computation only possible with non-indexed BufferGeometry.");return this}intersectsFrustum(e){return e.intersectsObject(this)}raycast(e,t){let n=this.geometry,s=this.matrixWorld,r=e.params.Line.threshold,o=n.drawRange;if(n.boundingSphere===null&&n.computeBoundingSphere(),Ao.copy(n.boundingSphere),Ao.applyMatrix4(s),Ao.radius+=r,e.ray.intersectsSphere(Ao)===!1)return;uu.copy(s).invert(),fr.copy(e.ray).applyMatrix4(uu);let a=r/((this.scale.x+this.scale.y+this.scale.z)/3),l=a*a,c=this.isLineSegments?2:1,h=n.index,u=n.attributes.position;if(h!==null){let f=Math.max(0,o.start),g=Math.min(h.count,o.start+o.count);for(let x=f,m=g-1;x<m;x+=c){let p=h.getX(x),y=h.getX(x+1),E=Co(this,e,fr,l,p,y,x);E&&t.push(E)}if(this.isLineLoop){let x=h.getX(g-1),m=h.getX(f),p=Co(this,e,fr,l,x,m,g-1);p&&t.push(p)}}else{let f=Math.max(0,o.start),g=Math.min(u.count,o.start+o.count);for(let x=f,m=g-1;x<m;x+=c){let p=Co(this,e,fr,l,x,x+1,x);p&&t.push(p)}if(this.isLineLoop){let x=Co(this,e,fr,l,g-1,f,g-1);x&&t.push(x)}}}updateMorphTargets(){let t=this.geometry.morphAttributes,n=Object.keys(t);if(n.length>0){let s=t[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,o=s.length;r<o;r++){let a=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[a]=r}}}}};function Co(i,e,t,n,s,r,o){let a=i.geometry.attributes.position;if(Ko.fromBufferAttribute(a,s),jo.fromBufferAttribute(a,r),t.distanceSqToSegment(Ko,jo,Gl,du)>n)return;Gl.applyMatrix4(i.matrixWorld);let c=e.ray.origin.distanceTo(Gl);if(!(c<e.near||c>e.far))return{distance:c,point:du.clone().applyMatrix4(i.matrixWorld),index:o,face:null,faceIndex:null,barycoord:null,object:i}}var fu=new P,pu=new P,Sr=class extends $o{constructor(e,t){super(e,t),this.isLineSegments=!0,this.type="LineSegments"}computeLineDistances(){let e=this.geometry;if(e.index===null){let t=e.attributes.position,n=[];for(let s=0,r=t.count;s<r;s+=2)fu.fromBufferAttribute(t,s),pu.fromBufferAttribute(t,s+1),n[s]=s===0?0:n[s-1],n[s+1]=n[s]+fu.distanceTo(pu);e.setAttribute("lineDistance",new Ke(n,1))}else Ue("LineSegments.computeLineDistances(): Computation only possible with non-indexed BufferGeometry.");return this}};var Jo=class extends un{constructor(e){super(),this.isPointsMaterial=!0,this.type="PointsMaterial",this.color=new L(16777215),this.map=null,this.alphaMap=null,this.size=1,this.sizeAttenuation=!0,this.fog=!0,this.setValues(e)}copy(e){return super.copy(e),this.color.copy(e.color),this.map=e.map,this.alphaMap=e.alphaMap,this.size=e.size,this.sizeAttenuation=e.sizeAttenuation,this.fog=e.fog,this}},mu=new rt,jl=new dn,Ro=new Pn,Po=new P,xi=class extends Yt{constructor(e=new ut,t=new Jo){super(),this.isPoints=!0,this.type="Points",this.geometry=e,this.material=t,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.updateMorphTargets()}copy(e,t){return super.copy(e,t),e.morphTargetInfluences!==void 0?this.morphTargetInfluences=e.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,e.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},e.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(e.material)?e.material.slice():e.material,this.geometry=e.geometry,this}intersectsFrustum(e){return e.intersectsObject(this)}raycast(e,t){let n=this.geometry,s=this.matrixWorld,r=e.params.Points.threshold,o=n.drawRange;if(n.boundingSphere===null&&n.computeBoundingSphere(),Ro.copy(n.boundingSphere),Ro.applyMatrix4(s),Ro.radius+=r,e.ray.intersectsSphere(Ro)===!1)return;mu.copy(s).invert(),jl.copy(e.ray).applyMatrix4(mu);let a=r/((this.scale.x+this.scale.y+this.scale.z)/3),l=a*a,c=n.index,d=n.attributes.position;if(c!==null){let u=Math.max(0,o.start),f=Math.min(c.count,o.start+o.count);for(let g=u,x=f;g<x;g++){let m=c.getX(g);Po.fromBufferAttribute(d,m),gu(Po,m,l,s,e,t,this)}}else{let u=Math.max(0,o.start),f=Math.min(d.count,o.start+o.count);for(let g=u,x=f;g<x;g++)Po.fromBufferAttribute(d,g),gu(Po,g,l,s,e,t,this)}}updateMorphTargets(){let t=this.geometry.morphAttributes,n=Object.keys(t);if(n.length>0){let s=t[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,o=s.length;r<o;r++){let a=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[a]=r}}}}};function gu(i,e,t,n,s,r,o){let a=jl.distanceSqToPoint(i);if(a<t){let l=new P;jl.closestPointToPoint(i,l),l.applyMatrix4(n);let c=s.ray.origin.distanceTo(l);if(c<s.near||c>s.far)return;r.push({distance:c,distanceToRay:Math.sqrt(a),point:l,index:e,face:null,faceIndex:null,barycoord:null,object:o})}}var Un=class extends Gt{constructor(e=[],t,n,s,r,o,a,l,c,h,d,u){super(null,o,a,l,c,h,s,r,d,u),this.isCompressedTexture=!0,this.image={width:t,height:n},this.mipmaps=e,this.flipY=!1,this.generateMipmaps=!1}};var br=class extends Gt{constructor(e=[],t=cs,n,s,r,o,a,l,c,h){super(e,t,n,s,r,o,a,l,c,h),this.isCubeTexture=!0,this.flipY=!1}get images(){return this.image}set images(e){this.image=e}},fn=class extends Gt{constructor(e,t,n,s,r,o,a,l,c){super(e,t,n,s,r,o,a,l,c),this.isCanvasTexture=!0,this.needsUpdate=!0}};var pn=class extends Gt{constructor(e,t,n=Gi,s,r,o,a=Pt,l=Pt,c,h=cn,d=1){if(h!==cn&&h!==vn)throw new Error("THREE.DepthTexture: format must be either THREE.DepthFormat or THREE.DepthStencilFormat");let u={width:e,height:t,depth:d};super(u,s,r,o,a,l,h,n,c),this.isDepthTexture=!0,this.flipY=!1,this.generateMipmaps=!1,this.compareFunction=null}copy(e){return super.copy(e),this.source=new hn(Object.assign({},e.image)),this.compareFunction=e.compareFunction,this}toJSON(e){let t=super.toJSON(e);return t.compareFunction=this.compareFunction,t}},wr=class extends pn{constructor(e,t=Gi,n=cs,s,r,o=Pt,a=Pt,l,c=cn){let h={width:e,height:e,depth:1},d=[h,h,h,h,h,h];super(e,e,t,n,s,r,o,a,l,c),this.image=d,this.isCubeDepthTexture=!0,this.isCubeTexture=!0}get images(){return this.image}set images(e){this.image=e}},Tr=class extends Gt{constructor(e=null){super(),this.sourceTexture=e,this.isExternalTexture=!0}copy(e){return super.copy(e),this.sourceTexture=e.sourceTexture,this}},Nn=class i extends ut{constructor(e=1,t=1,n=1,s=1,r=1,o=1){super(),this.type="BoxGeometry",this.parameters={width:e,height:t,depth:n,widthSegments:s,heightSegments:r,depthSegments:o};let a=this;s=Math.floor(s),r=Math.floor(r),o=Math.floor(o);let l=[],c=[],h=[],d=[],u=0,f=0;g("z","y","x",-1,-1,n,t,e,o,r,0),g("z","y","x",1,-1,n,t,-e,o,r,1),g("x","z","y",1,1,e,n,t,s,o,2),g("x","z","y",1,-1,e,n,-t,s,o,3),g("x","y","z",1,-1,e,t,n,s,r,4),g("x","y","z",-1,-1,e,t,-n,s,r,5),this.setIndex(l),this.setAttribute("position",new Ke(c,3)),this.setAttribute("normal",new Ke(h,3)),this.setAttribute("uv",new Ke(d,2));function g(x,m,p,y,E,_,T,w,v,S,I){let R=_/v,U=T/S,F=_/2,O=T/2,C=w/2,k=v+1,X=S+1,H=0,te=0,q=new P;for(let J=0;J<X;J++){let ie=J*U-O;for(let Se=0;Se<k;Se++){let Re=Se*R-F;q[x]=Re*y,q[m]=ie*E,q[p]=C,c.push(q.x,q.y,q.z),q[x]=0,q[m]=0,q[p]=w>0?1:-1,h.push(q.x,q.y,q.z),d.push(Se/v),d.push(1-J/S),H+=1}}for(let J=0;J<S;J++)for(let ie=0;ie<v;ie++){let Se=u+ie+k*J,Re=u+ie+k*(J+1),Z=u+(ie+1)+k*(J+1),ae=u+(ie+1)+k*J;l.push(Se,Re,ae),l.push(Re,Z,ae),te+=6}a.addGroup(f,te,I),f+=te,u+=H}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new i(e.width,e.height,e.depth,e.widthSegments,e.heightSegments,e.depthSegments)}};var Er=class i extends ut{constructor(e=1,t=1,n=1,s=32,r=1,o=!1,a=0,l=Math.PI*2){super(),this.type="CylinderGeometry",this.parameters={radiusTop:e,radiusBottom:t,height:n,radialSegments:s,heightSegments:r,openEnded:o,thetaStart:a,thetaLength:l};let c=this;s=Math.floor(s),r=Math.floor(r);let h=[],d=[],u=[],f=[],g=0,x=[],m=n/2,p=0;y(),o===!1&&(e>0&&E(!0),t>0&&E(!1)),this.setIndex(h),this.setAttribute("position",new Ke(d,3)),this.setAttribute("normal",new Ke(u,3)),this.setAttribute("uv",new Ke(f,2));function y(){let _=new P,T=new P,w=0,v=(t-e)/n;for(let S=0;S<=r;S++){let I=[],R=S/r,U=R*(t-e)+e;for(let F=0;F<=s;F++){let O=F/s,C=O*l+a,k=Math.sin(C),X=Math.cos(C);T.x=U*k,T.y=-R*n+m,T.z=U*X,d.push(T.x,T.y,T.z),_.set(k,v,X).normalize(),u.push(_.x,_.y,_.z),f.push(O,1-R),I.push(g++)}x.push(I)}for(let S=0;S<s;S++)for(let I=0;I<r;I++){let R=x[I][S],U=x[I+1][S],F=x[I+1][S+1],O=x[I][S+1];(e>0||I!==0)&&(h.push(R,U,O),w+=3),(t>0||I!==r-1)&&(h.push(U,F,O),w+=3)}c.addGroup(p,w,0),p+=w}function E(_){let T=g,w=new oe,v=new P,S=0,I=_===!0?e:t,R=_===!0?1:-1;for(let F=1;F<=s;F++)d.push(0,m*R,0),u.push(0,R,0),f.push(.5,.5),g++;let U=g;for(let F=0;F<=s;F++){let C=F/s*l+a,k=Math.cos(C),X=Math.sin(C);v.x=I*X,v.y=m*R,v.z=I*k,d.push(v.x,v.y,v.z),u.push(0,R,0),w.x=k*.5+.5,w.y=X*.5*R+.5,f.push(w.x,w.y),g++}for(let F=0;F<s;F++){let O=T+F,C=U+F;_===!0?h.push(C,C+1,O):h.push(C+1,C,O),S+=3}c.addGroup(p,S,_===!0?1:2),p+=S}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new i(e.radiusTop,e.radiusBottom,e.height,e.radialSegments,e.heightSegments,e.openEnded,e.thetaStart,e.thetaLength)}};var Ar=class i extends ut{constructor(e=[],t=[],n=1,s=0){super(),this.type="PolyhedronGeometry",this.parameters={vertices:e,indices:t,radius:n,detail:s};let r=[],o=[];a(s),c(n),h(),this.setAttribute("position",new Ke(r,3)),this.setAttribute("normal",new Ke(r.slice(),3)),this.setAttribute("uv",new Ke(o,2)),s===0?this.computeVertexNormals():this.normalizeNormals();function a(y){let E=new P,_=new P,T=new P;for(let w=0;w<t.length;w+=3)f(t[w+0],E),f(t[w+1],_),f(t[w+2],T),l(E,_,T,y)}function l(y,E,_,T){let w=T+1,v=[];for(let S=0;S<=w;S++){v[S]=[];let I=y.clone().lerp(_,S/w),R=E.clone().lerp(_,S/w),U=w-S;for(let F=0;F<=U;F++)F===0&&S===w?v[S][F]=I:v[S][F]=I.clone().lerp(R,F/U)}for(let S=0;S<w;S++)for(let I=0;I<2*(w-S)-1;I++){let R=Math.floor(I/2);I%2===0?(u(v[S][R+1]),u(v[S+1][R]),u(v[S][R])):(u(v[S][R+1]),u(v[S+1][R+1]),u(v[S+1][R]))}}function c(y){let E=new P;for(let _=0;_<r.length;_+=3)E.x=r[_+0],E.y=r[_+1],E.z=r[_+2],E.normalize().multiplyScalar(y),r[_+0]=E.x,r[_+1]=E.y,r[_+2]=E.z}function h(){let y=new P;for(let E=0;E<r.length;E+=3){y.x=r[E+0],y.y=r[E+1],y.z=r[E+2];let _=m(y)/2/Math.PI+.5,T=p(y)/Math.PI+.5;o.push(_,1-T)}g(),d()}function d(){for(let y=0;y<o.length;y+=6){let E=o[y+0],_=o[y+2],T=o[y+4],w=Math.max(E,_,T),v=Math.min(E,_,T);w>.9&&v<.1&&(E<.2&&(o[y+0]+=1),_<.2&&(o[y+2]+=1),T<.2&&(o[y+4]+=1))}}function u(y){r.push(y.x,y.y,y.z)}function f(y,E){let _=y*3;E.x=e[_+0],E.y=e[_+1],E.z=e[_+2]}function g(){let y=new P,E=new P,_=new P,T=new P,w=new oe,v=new oe,S=new oe;for(let I=0,R=0;I<r.length;I+=9,R+=6){y.set(r[I+0],r[I+1],r[I+2]),E.set(r[I+3],r[I+4],r[I+5]),_.set(r[I+6],r[I+7],r[I+8]),w.set(o[R+0],o[R+1]),v.set(o[R+2],o[R+3]),S.set(o[R+4],o[R+5]),T.copy(y).add(E).add(_).divideScalar(3);let U=m(T);x(w,R+0,y,U),x(v,R+2,E,U),x(S,R+4,_,U)}}function x(y,E,_,T){T<0&&y.x===1&&(o[E]=y.x-1),_.x===0&&_.z===0&&(o[E]=T/2/Math.PI+.5)}function m(y){return Math.atan2(y.z,-y.x)}function p(y){return Math.atan2(-y.y,Math.sqrt(y.x*y.x+y.z*y.z))}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new i(e.vertices,e.indices,e.radius,e.detail)}};var Io=new P,Do=new P,Wl=new P,Lo=new on,Cr=class extends ut{constructor(e=null,t=1){if(super(),this.type="EdgesGeometry",this.parameters={geometry:e,thresholdAngle:t},e!==null){let s=Math.pow(10,4),r=Math.cos(Cs*t),o=e.getIndex(),a=e.getAttribute("position"),l=o?o.count:a.count,c=[0,0,0],h=["a","b","c"],d=new Array(3),u=new Map,f=[];for(let g=0;g<l;g+=3){o?(c[0]=o.getX(g),c[1]=o.getX(g+1),c[2]=o.getX(g+2)):(c[0]=g,c[1]=g+1,c[2]=g+2);let{a:x,b:m,c:p}=Lo;if(x.fromBufferAttribute(a,c[0]),m.fromBufferAttribute(a,c[1]),p.fromBufferAttribute(a,c[2]),Lo.getNormal(Wl),d[0]=`${Math.round(x.x*s)},${Math.round(x.y*s)},${Math.round(x.z*s)}`,d[1]=`${Math.round(m.x*s)},${Math.round(m.y*s)},${Math.round(m.z*s)}`,d[2]=`${Math.round(p.x*s)},${Math.round(p.y*s)},${Math.round(p.z*s)}`,!(d[0]===d[1]||d[1]===d[2]||d[2]===d[0]))for(let y=0;y<3;y++){let E=(y+1)%3,_=d[y],T=d[E],w=Lo[h[y]],v=Lo[h[E]],S=`${_}_${T}`,I=`${T}_${_}`,R=u.get(I);R?(Wl.dot(R.normal)<=r&&(f.push(w.x,w.y,w.z),f.push(v.x,v.y,v.z)),u.set(I,null)):u.has(S)||u.set(S,{index0:c[y],index1:c[E],normal:Wl.clone()})}}for(let g of u.values())if(g){let{index0:x,index1:m}=g;Io.fromBufferAttribute(a,x),Do.fromBufferAttribute(a,m),f.push(Io.x,Io.y,Io.z),f.push(Do.x,Do.y,Do.z)}this.setAttribute("position",new Ke(f,3))}}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}};var Rr=class i extends Ar{constructor(e=1,t=0){let n=(1+Math.sqrt(5))/2,s=[-1,n,0,1,n,0,-1,-n,0,1,-n,0,0,-1,n,0,1,n,0,-1,-n,0,1,-n,n,0,-1,n,0,1,-n,0,-1,-n,0,1],r=[0,11,5,0,5,1,0,1,7,0,7,10,0,10,11,1,5,9,5,11,4,11,10,2,10,7,6,7,1,8,3,9,4,3,4,2,3,2,6,3,6,8,3,8,9,4,9,5,2,4,11,6,2,10,8,6,7,9,8,1];super(s,r,e,t),this.type="IcosahedronGeometry",this.parameters={radius:e,detail:t}}static fromJSON(e){return new i(e.radius,e.detail)}};var Pr=class i extends Ar{constructor(e=1,t=0){let n=[1,0,0,-1,0,0,0,1,0,0,-1,0,0,0,1,0,0,-1],s=[0,2,4,0,4,3,0,3,5,0,5,2,1,2,5,1,5,3,1,3,4,1,4,2];super(n,s,e,t),this.type="OctahedronGeometry",this.parameters={radius:e,detail:t}}static fromJSON(e){return new i(e.radius,e.detail)}},Tt=class i extends ut{constructor(e=1,t=1,n=1,s=1){super(),this.type="PlaneGeometry",this.parameters={width:e,height:t,widthSegments:n,heightSegments:s};let r=e/2,o=t/2,a=Math.floor(n),l=Math.floor(s),c=a+1,h=l+1,d=e/a,u=t/l,f=[],g=[],x=[],m=[];for(let p=0;p<h;p++){let y=p*u-o;for(let E=0;E<c;E++){let _=E*d-r;g.push(_,-y,0),x.push(0,0,1),m.push(E/a),m.push(1-p/l)}}for(let p=0;p<l;p++)for(let y=0;y<a;y++){let E=y+c*p,_=y+c*(p+1),T=y+1+c*(p+1),w=y+1+c*p;f.push(E,_,w),f.push(_,T,w)}this.setIndex(f),this.setAttribute("position",new Ke(g,3)),this.setAttribute("normal",new Ke(x,3)),this.setAttribute("uv",new Ke(m,2))}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new i(e.width,e.height,e.widthSegments,e.heightSegments)}},qi=class i extends ut{constructor(e=.5,t=1,n=32,s=1,r=0,o=Math.PI*2){super(),this.type="RingGeometry",this.parameters={innerRadius:e,outerRadius:t,thetaSegments:n,phiSegments:s,thetaStart:r,thetaLength:o},n=Math.max(3,n),s=Math.max(1,s);let a=[],l=[],c=[],h=[],d=e,u=(t-e)/s,f=new P,g=new oe;for(let x=0;x<=s;x++){for(let m=0;m<=n;m++){let p=r+m/n*o;f.x=d*Math.cos(p),f.y=d*Math.sin(p),l.push(f.x,f.y,f.z),c.push(0,0,1),g.x=(f.x/t+1)/2,g.y=(f.y/t+1)/2,h.push(g.x,g.y)}d+=u}for(let x=0;x<s;x++){let m=x*(n+1);for(let p=0;p<n;p++){let y=p+m,E=y,_=y+n+1,T=y+n+2,w=y+1;a.push(E,_,w),a.push(_,T,w)}}this.setIndex(a),this.setAttribute("position",new Ke(l,3)),this.setAttribute("normal",new Ke(c,3)),this.setAttribute("uv",new Ke(h,2))}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new i(e.innerRadius,e.outerRadius,e.thetaSegments,e.phiSegments,e.thetaStart,e.thetaLength)}};var Ei=class i extends ut{constructor(e=1,t=32,n=16,s=0,r=Math.PI*2,o=0,a=Math.PI){super(),this.type="SphereGeometry",this.parameters={radius:e,widthSegments:t,heightSegments:n,phiStart:s,phiLength:r,thetaStart:o,thetaLength:a},t=Math.max(3,Math.floor(t)),n=Math.max(2,Math.floor(n));let l=Math.min(o+a,Math.PI),c=0,h=[],d=new P,u=new P,f=[],g=[],x=[],m=[];for(let p=0;p<=n;p++){let y=[],E=p/n,_=o+E*a,T=e*Math.cos(_),w=Math.sqrt(e*e-T*T),v=0;p===0&&o===0?v=.5/t:p===n&&l===Math.PI&&(v=-.5/t);for(let S=0;S<=t;S++){let I=S/t,R=s+I*r;d.x=-w*Math.cos(R),d.y=T,d.z=w*Math.sin(R),g.push(d.x,d.y,d.z),u.copy(d).normalize(),x.push(u.x,u.y,u.z),m.push(I+v,1-E),y.push(c++)}h.push(y)}for(let p=0;p<n;p++)for(let y=0;y<t;y++){let E=h[p][y+1],_=h[p][y],T=h[p+1][y],w=h[p+1][y+1];(p!==0||o>0)&&f.push(E,_,w),(p!==n-1||l<Math.PI)&&f.push(_,T,w)}this.setIndex(f),this.setAttribute("position",new Ke(g,3)),this.setAttribute("normal",new Ke(x,3)),this.setAttribute("uv",new Ke(m,2))}copy(e){return super.copy(e),this.parameters=Object.assign({},e.parameters),this}static fromJSON(e){return new i(e.radius,e.widthSegments,e.heightSegments,e.phiStart,e.phiLength,e.thetaStart,e.thetaLength)}};function ds(i){let e={};for(let t in i){e[t]={};for(let n in i[t]){let s=i[t][n];if(vu(s))s.isRenderTargetTexture?(Ue("UniformsUtils: Textures of render targets cannot be cloned via cloneUniforms() or mergeUniforms()."),e[t][n]=null):e[t][n]=s.clone();else if(Array.isArray(s))if(vu(s[0])){let r=[];for(let o=0,a=s.length;o<a;o++)r[o]=s[o].clone();e[t][n]=r}else e[t][n]=s.slice();else e[t][n]=s}}return e}function ni(i){let e={};for(let t=0;t<i.length;t++){let n=ds(i[t]);for(let s in n)e[s]=n[s]}return e}function vu(i){return i&&(i.isColor||i.isMatrix3||i.isMatrix4||i.isVector2||i.isVector3||i.isVector4||i.isTexture||i.isQuaternion)}function x0(i){let e=[];for(let t=0;t<i.length;t++)e.push(i[t].clone());return e}function wc(i){let e=i.getRenderTarget();return e===null?i.outputColorSpace:e.isXRRenderTarget===!0?e.texture.colorSpace:Ye.workingColorSpace}var xn={clone:ds,merge:ni},y0=`void main() {
	gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
}`,_0=`void main() {
	gl_FragColor = vec4( 1.0, 0.0, 0.0, 1.0 );
}`,ve=class extends un{constructor(e){super(),this.isShaderMaterial=!0,this.type="ShaderMaterial",this.defines={},this.uniforms={},this.uniformsGroups=[],this.vertexShader=y0,this.fragmentShader=_0,this.linewidth=1,this.wireframe=!1,this.wireframeLinewidth=1,this.fog=!1,this.lights=!1,this.clipping=!1,this.forceSinglePass=!0,this.extensions={clipCullDistance:!1,multiDraw:!1},this.defaultAttributeValues={color:[1,1,1],uv:[0,0],uv1:[0,0]},this.index0AttributeName=void 0,this.uniformsNeedUpdate=!1,this.glslVersion=null,e!==void 0&&this.setValues(e)}copy(e){return super.copy(e),this.fragmentShader=e.fragmentShader,this.vertexShader=e.vertexShader,this.uniforms=ds(e.uniforms),this.uniformsGroups=x0(e.uniformsGroups),this.defines=Object.assign({},e.defines),this.wireframe=e.wireframe,this.wireframeLinewidth=e.wireframeLinewidth,this.fog=e.fog,this.lights=e.lights,this.clipping=e.clipping,this.extensions=Object.assign({},e.extensions),this.glslVersion=e.glslVersion,this.defaultAttributeValues=Object.assign({},e.defaultAttributeValues),this.index0AttributeName=e.index0AttributeName,this.uniformsNeedUpdate=e.uniformsNeedUpdate,this}toJSON(e){let t=super.toJSON(e);t.glslVersion=this.glslVersion,t.uniforms={};for(let s in this.uniforms){let o=this.uniforms[s].value;o&&o.isTexture?t.uniforms[s]={type:"t",value:o.toJSON(e).uuid}:o&&o.isColor?t.uniforms[s]={type:"c",value:o.getHex()}:o&&o.isVector2?t.uniforms[s]={type:"v2",value:o.toArray()}:o&&o.isVector3?t.uniforms[s]={type:"v3",value:o.toArray()}:o&&o.isVector4?t.uniforms[s]={type:"v4",value:o.toArray()}:o&&o.isMatrix3?t.uniforms[s]={type:"m3",value:o.toArray()}:o&&o.isMatrix4?t.uniforms[s]={type:"m4",value:o.toArray()}:t.uniforms[s]={value:o}}Object.keys(this.defines).length>0&&(t.defines=this.defines),t.vertexShader=this.vertexShader,t.fragmentShader=this.fragmentShader,t.lights=this.lights,t.clipping=this.clipping;let n={};for(let s in this.extensions)this.extensions[s]===!0&&(n[s]=!0);return Object.keys(n).length>0&&(t.extensions=n),t}fromJSON(e,t){if(super.fromJSON(e,t),e.uniforms!==void 0)for(let n in e.uniforms){let s=e.uniforms[n];switch(this.uniforms[n]={},s.type){case"t":this.uniforms[n].value=t[s.value]||null;break;case"c":this.uniforms[n].value=new L().setHex(s.value);break;case"v2":this.uniforms[n].value=new oe().fromArray(s.value);break;case"v3":this.uniforms[n].value=new P().fromArray(s.value);break;case"v4":this.uniforms[n].value=new vt().fromArray(s.value);break;case"m3":this.uniforms[n].value=new ze().fromArray(s.value);break;case"m4":this.uniforms[n].value=new rt().fromArray(s.value);break;default:this.uniforms[n].value=s.value}}if(e.defines!==void 0&&(this.defines=e.defines),e.vertexShader!==void 0&&(this.vertexShader=e.vertexShader),e.fragmentShader!==void 0&&(this.fragmentShader=e.fragmentShader),e.glslVersion!==void 0&&(this.glslVersion=e.glslVersion),e.extensions!==void 0)for(let n in e.extensions)this.extensions[n]=e.extensions[n];return e.lights!==void 0&&(this.lights=e.lights),e.clipping!==void 0&&(this.clipping=e.clipping),this}},Hs=class extends ve{constructor(e){super(e),this.isRawShaderMaterial=!0,this.type="RawShaderMaterial"}};var Qo=class extends un{constructor(e){super(),this.isMeshDepthMaterial=!0,this.type="MeshDepthMaterial",this.depthPacking=Zu,this.map=null,this.alphaMap=null,this.displacementMap=null,this.displacementScale=1,this.displacementBias=0,this.wireframe=!1,this.wireframeLinewidth=1,this.setValues(e)}copy(e){return super.copy(e),this.depthPacking=e.depthPacking,this.map=e.map,this.alphaMap=e.alphaMap,this.displacementMap=e.displacementMap,this.displacementScale=e.displacementScale,this.displacementBias=e.displacementBias,this.wireframe=e.wireframe,this.wireframeLinewidth=e.wireframeLinewidth,this}},ea=class extends un{constructor(e){super(),this.isMeshDistanceMaterial=!0,this.type="MeshDistanceMaterial",this.map=null,this.alphaMap=null,this.displacementMap=null,this.displacementScale=1,this.displacementBias=0,this.setValues(e)}copy(e){return super.copy(e),this.map=e.map,this.alphaMap=e.alphaMap,this.displacementMap=e.displacementMap,this.displacementScale=e.displacementScale,this.displacementBias=e.displacementBias,this}};function Ts(i,e){return!i||i.constructor===e?i:typeof e.BYTES_PER_ELEMENT=="number"?new e(i):Array.prototype.slice.call(i)}function Uo(i){return i!==void 0&&i.inTangents!==void 0&&i.outTangents!==void 0}var Fn=class{constructor(e,t,n,s){this.parameterPositions=e,this._cachedIndex=0,this.resultBuffer=s!==void 0?s:new t.constructor(n),this.sampleValues=t,this.valueSize=n,this.settings=null,this.DefaultSettings_={}}evaluate(e){let t=this.parameterPositions,n=this._cachedIndex,s=t[n],r=t[n-1];i:{e:{let o;t:{n:if(!(e<s)){for(let a=n+2;;){if(s===void 0){if(e<r)break n;return n=t.length,this._cachedIndex=n,this.copySampleValue_(n-1)}if(n===a)break;if(r=s,s=t[++n],e<s)break e}o=t.length;break t}if(!(e>=r)){let a=t[1];e<a&&(n=2,r=a);for(let l=n-2;;){if(r===void 0)return this._cachedIndex=0,this.copySampleValue_(0);if(n===l)break;if(s=r,r=t[--n-1],e>=r)break e}o=n,n=0;break t}break i}for(;n<o;){let a=n+o>>>1;e<t[a]?o=a:n=a+1}if(s=t[n],r=t[n-1],r===void 0)return this._cachedIndex=0,this.copySampleValue_(0);if(s===void 0)return n=t.length,this._cachedIndex=n,this.copySampleValue_(n-1)}this._cachedIndex=n,this.intervalChanged_(n,r,s)}return this.interpolate_(n,r,e,s)}getSettings_(){return this.settings||this.DefaultSettings_}copySampleValue_(e){let t=this.resultBuffer,n=this.sampleValues,s=this.valueSize,r=e*s;for(let o=0;o!==s;++o)t[o]=n[r+o];return t}interpolate_(){throw new Error("THREE.Interpolant: Call to abstract method.")}intervalChanged_(){}},ta=class extends Fn{constructor(e,t,n,s){super(e,t,n,s),this._weightPrev=-0,this._offsetPrev=-0,this._weightNext=-0,this._offsetNext=-0,this.DefaultSettings_={endingStart:Yl,endingEnd:Yl}}intervalChanged_(e,t,n){let s=this.parameterPositions,r=e-2,o=e+1,a=s[r],l=s[o];if(a===void 0)switch(this.getSettings_().endingStart){case Zl:r=e,a=2*t-n;break;case Kl:r=s.length-2,a=t+s[r]-s[r+1];break;default:r=e,a=n}if(l===void 0)switch(this.getSettings_().endingEnd){case Zl:o=e,l=2*n-t;break;case Kl:o=1,l=n+s[1]-s[0];break;default:o=e-1,l=t}let c=(n-t)*.5,h=this.valueSize;this._weightPrev=c/(t-a),this._weightNext=c/(l-n),this._offsetPrev=r*h,this._offsetNext=o*h}interpolate_(e,t,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=e*a,c=l-a,h=this._offsetPrev,d=this._offsetNext,u=this._weightPrev,f=this._weightNext,g=(n-t)/(s-t),x=g*g,m=x*g,p=-u*m+2*u*x-u*g,y=(1+u)*m+(-1.5-2*u)*x+(-.5+u)*g+1,E=(-1-f)*m+(1.5+f)*x+.5*g,_=f*m-f*x;for(let T=0;T!==a;++T)r[T]=p*o[h+T]+y*o[c+T]+E*o[l+T]+_*o[d+T];return r}},ia=class extends Fn{constructor(e,t,n,s){super(e,t,n,s)}interpolate_(e,t,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=e*a,c=l-a,h=(n-t)/(s-t),d=1-h;for(let u=0;u!==a;++u)r[u]=o[c+u]*d+o[l+u]*h;return r}},na=class extends Fn{constructor(e,t,n,s){super(e,t,n,s)}interpolate_(e){return this.copySampleValue_(e-1)}},sa=class extends Fn{interpolate_(e,t,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=e*a,c=l-a,h=this.inTangents,d=this.outTangents;if(!h||!d){let g=(n-t)/(s-t),x=1-g;for(let m=0;m!==a;++m)r[m]=o[c+m]*x+o[l+m]*g;return r}let u=a*2,f=e-1;for(let g=0;g!==a;++g){let x=o[c+g],m=o[l+g],p=f*u+g*2,y=d[p],E=d[p+1],_=e*u+g*2,T=h[_],w=h[_+1],v=S0(n,t,y,T,s);r[g]=cd(v,x,E,w,m)}return r}};function cd(i,e,t,n,s){let r=1-i;return r*r*r*e+3*r*r*i*t+3*r*i*i*n+i*i*i*s}function M0(i,e,t,n,s){let r=1-i;return 3*r*r*(t-e)+6*r*i*(n-t)+3*i*i*(s-n)}function S0(i,e,t,n,s){let r=(i-e)/(s-e);for(let o=0;o<8;o++){let a=cd(r,e,t,n,s)-i;if(Math.abs(a)<1e-10)break;let l=M0(r,e,t,n,s);if(Math.abs(l)<1e-10)break;r=Math.max(0,Math.min(1,r-a/l))}return r}var Ai=class{constructor(e,t,n,s){if(e===void 0)throw new Error("THREE.KeyframeTrack: track name is undefined");if(t===void 0||t.length===0)throw new Error("THREE.KeyframeTrack: no keyframes in track named "+e);this.name=e,this.times=Ts(t,this.TimeBufferType),this.values=Ts(n,this.ValueBufferType),this.setInterpolation(s||this.DefaultInterpolation)}static toJSON(e){let t=e.constructor,n;if(t.toJSON!==this.toJSON)n=t.toJSON(e);else{n={name:e.name,times:Ts(e.times,Array),values:Ts(e.values,Array)};let s=e.getInterpolation();s!==e.DefaultInterpolation&&(n.interpolation=s),Uo(e.settings)&&(n.settings={inTangents:Ts(e.settings.inTangents,Array),outTangents:Ts(e.settings.outTangents,Array)})}return n.type=e.ValueTypeName,n}InterpolantFactoryMethodDiscrete(e){return new na(this.times,this.values,this.getValueSize(),e)}InterpolantFactoryMethodLinear(e){return new ia(this.times,this.values,this.getValueSize(),e)}InterpolantFactoryMethodSmooth(e){return new ta(this.times,this.values,this.getValueSize(),e)}InterpolantFactoryMethodBezier(e){let t=new sa(this.times,this.values,this.getValueSize(),e);return this.settings&&(t.inTangents=this.settings.inTangents,t.outTangents=this.settings.outTangents),t}setInterpolation(e){let t;switch(e){case ss:t=this.InterpolantFactoryMethodDiscrete;break;case Ls:t=this.InterpolantFactoryMethodLinear;break;case ko:t=this.InterpolantFactoryMethodSmooth;break;case ql:t=this.InterpolantFactoryMethodBezier;break}if(t===void 0){let n="unsupported interpolation for "+this.ValueTypeName+" keyframe track named "+this.name;if(this.createInterpolant===void 0)if(e!==this.DefaultInterpolation)this.setInterpolation(this.DefaultInterpolation);else throw new Error(n);return Ue("KeyframeTrack:",n),this}return this.createInterpolant=t,this}getInterpolation(){switch(this.createInterpolant){case this.InterpolantFactoryMethodDiscrete:return ss;case this.InterpolantFactoryMethodLinear:return Ls;case this.InterpolantFactoryMethodSmooth:return ko;case this.InterpolantFactoryMethodBezier:return ql}}getValueSize(){return this.values.length/this.times.length}shift(e){if(e!==0){let t=this.times;for(let n=0,s=t.length;n!==s;++n)t[n]+=e;Uo(this.settings)&&(xu(this.settings.inTangents,e),xu(this.settings.outTangents,e))}return this}scale(e){if(e!==1){let t=this.times;for(let n=0,s=t.length;n!==s;++n)t[n]*=e;Uo(this.settings)&&(yu(this.settings.inTangents,e),yu(this.settings.outTangents,e))}return this}trim(e,t){let n=this.times,s=n.length,r=0,o=s-1;for(;r!==s&&n[r]<e;)++r;for(;o!==-1&&n[o]>t;)--o;if(++o,r!==0||o!==s){r>=o&&(o=Math.max(o,1),r=o-1);let a=this.getValueSize();this.times=n.slice(r,o),this.values=this.values.slice(r*a,o*a)}return this}validate(){let e=!0,t=this.getValueSize();t-Math.floor(t)!==0&&(Fe("KeyframeTrack: Invalid value size in track.",this),e=!1);let n=this.times,s=this.values,r=n.length;r===0&&(Fe("KeyframeTrack: Track is empty.",this),e=!1);let o=null;for(let a=0;a!==r;a++){let l=n[a];if(typeof l=="number"&&isNaN(l)){Fe("KeyframeTrack: Time is not a valid number.",this,a,l),e=!1;break}if(o!==null&&o>l){Fe("KeyframeTrack: Out of order keys.",this,a,l,o),e=!1;break}o=l}if(s!==void 0&&zg(s))for(let a=0,l=s.length;a!==l;++a){let c=s[a];if(isNaN(c)){Fe("KeyframeTrack: Value is not a valid number.",this,a,c),e=!1;break}}return e}optimize(){let e=this.times.slice(),t=this.values.slice(),n=this.getValueSize(),s=this.getInterpolation()===ko,r=e.length-1,o=1;for(let a=1;a<r;++a){let l=!1,c=e[a],h=e[a+1];if(c!==h&&(a!==1||c!==e[0]))if(s)l=!0;else{let d=a*n,u=d-n,f=d+n;for(let g=0;g!==n;++g){let x=t[d+g];if(x!==t[u+g]||x!==t[f+g]){l=!0;break}}}if(l){if(a!==o){e[o]=e[a];let d=a*n,u=o*n;for(let f=0;f!==n;++f)t[u+f]=t[d+f]}++o}}if(r>0){e[o]=e[r];for(let a=r*n,l=o*n,c=0;c!==n;++c)t[l+c]=t[a+c];++o}return o!==e.length?(this.times=e.slice(0,o),this.values=t.slice(0,o*n)):(this.times=e,this.values=t),this}clone(){let e=this.times.slice(),t=this.values.slice(),n=this.constructor,s=new n(this.name,e,t);return s.createInterpolant=this.createInterpolant,Uo(this.settings)&&(s.settings={inTangents:this.settings.inTangents.slice(),outTangents:this.settings.outTangents.slice()}),s}};function xu(i,e){for(let t=0,n=i.length;t!==n;t+=2)i[t]+=e}function yu(i,e){for(let t=0,n=i.length;t!==n;t+=2)i[t]*=e}Ai.prototype.ValueTypeName="";Ai.prototype.TimeBufferType=Float32Array;Ai.prototype.ValueBufferType=Float32Array;Ai.prototype.DefaultInterpolation=Ls;var kn=class extends Ai{constructor(e,t,n){super(e,t,n)}};kn.prototype.ValueTypeName="bool";kn.prototype.ValueBufferType=Array;kn.prototype.DefaultInterpolation=ss;kn.prototype.InterpolantFactoryMethodLinear=void 0;kn.prototype.InterpolantFactoryMethodSmooth=void 0;var ra=class extends Ai{constructor(e,t,n,s){super(e,t,n,s)}};ra.prototype.ValueTypeName="color";var oa=class extends Ai{constructor(e,t,n,s){super(e,t,n,s)}};oa.prototype.ValueTypeName="number";var aa=class extends Fn{constructor(e,t,n,s){super(e,t,n,s)}interpolate_(e,t,n,s){let r=this.resultBuffer,o=this.sampleValues,a=this.valueSize,l=(n-t)/(s-t),c=e*a;for(let h=c+a;c!==h;c+=4)ui.slerpFlat(r,0,o,c-a,o,c,l);return r}},Ir=class extends Ai{constructor(e,t,n,s){super(e,t,n,s)}InterpolantFactoryMethodLinear(e){return new aa(this.times,this.values,this.getValueSize(),e)}};Ir.prototype.ValueTypeName="quaternion";Ir.prototype.InterpolantFactoryMethodSmooth=void 0;var zn=class extends Ai{constructor(e,t,n){super(e,t,n)}};zn.prototype.ValueTypeName="string";zn.prototype.ValueBufferType=Array;zn.prototype.DefaultInterpolation=ss;zn.prototype.InterpolantFactoryMethodLinear=void 0;zn.prototype.InterpolantFactoryMethodSmooth=void 0;var la=class extends Ai{constructor(e,t,n,s){super(e,t,n,s)}};la.prototype.ValueTypeName="vector";var ca=class{constructor(e,t,n){let s=this,r=!1,o=0,a=0,l,c=[];this.onStart=void 0,this.onLoad=e,this.onProgress=t,this.onError=n,this._abortController=null,this.itemStart=function(h){a++,r===!1&&s.onStart!==void 0&&s.onStart(h,o,a),r=!0},this.itemEnd=function(h){o++,s.onProgress!==void 0&&s.onProgress(h,o,a),o===a&&(r=!1,s.onLoad!==void 0&&s.onLoad())},this.itemError=function(h){s.onError!==void 0&&s.onError(h)},this.resolveURL=function(h){return h=h.normalize("NFC"),l?l(h):h},this.setURLModifier=function(h){return l=h,this},this.addHandler=function(h,d){return c.push(h,d),this},this.removeHandler=function(h){let d=c.indexOf(h);return d!==-1&&c.splice(d,2),this},this.getHandler=function(h){for(let d=0,u=c.length;d<u;d+=2){let f=c[d],g=c[d+1];if(f.global&&(f.lastIndex=0),f.test(h))return g}return null},this.abort=function(){return this.abortController.abort(),this._abortController=null,this}}get abortController(){return this._abortController||(this._abortController=new AbortController),this._abortController}},hd=new ca,ha=class{constructor(e){this.manager=e!==void 0?e:hd,this.crossOrigin="anonymous",this.withCredentials=!1,this.path="",this.resourcePath="",this.requestHeader={},this.priority="auto",this.cache="default",typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}load(){}loadAsync(e,t){let n=this;return new Promise(function(s,r){n.load(e,s,t,r)})}parse(){}setCrossOrigin(e){return this.crossOrigin=e,this}setWithCredentials(e){return this.withCredentials=e,this}setPath(e){return this.path=e,this}setResourcePath(e){return this.resourcePath=e,this}setRequestHeader(e){return this.requestHeader=e,this}setPriority(e){return this.priority=e,this}setCache(e){return this.cache=e,this}abort(){return this}};ha.DEFAULT_MATERIAL_NAME="__DEFAULT";var Vs=class extends Yt{static registerNode(e){this.prototype._lightNode=e}constructor(e,t=1){super(),this.isLight=!0,this.type="Light",this.color=new L(e),this.intensity=t}copy(e,t){return super.copy(e,t),this.color.copy(e.color),this.intensity=e.intensity,this}toJSON(e){let t=super.toJSON(e);return t.object.color=this.color.getHex(),t.object.intensity=this.intensity,t}};var Xl=new rt,_u=new P,Mu=new P,Dr=class{constructor(e){this.camera=e,this.intensity=1,this.bias=0,this.biasNode=null,this.normalBias=0,this.radius=1,this.blurSamples=8,this.mapSize=new oe(512,512),this.mapType=ii,this.map=null,this.mapPass=null,this.matrix=new rt,this.autoUpdate=!0,this.needsUpdate=!1,this._frustum=new Ln,this._frameExtents=new oe(1,1),this._viewportCount=1,this._viewports=[new vt(0,0,1,1)]}getViewportCount(){return this._viewportCount}getCamera(){return this.camera}getFrustum(){return this._frustum}updateMatrices(e){let t=this.camera;_u.setFromMatrixPosition(e.matrixWorld),t.position.copy(_u),Mu.setFromMatrixPosition(e.target.matrixWorld),t.lookAt(Mu),t.updateMatrixWorld(),this._updateMatrix(t,this.matrix,this._frustum)}_updateMatrix(e,t,n,s){Xl.multiplyMatrices(e.projectionMatrix,e.matrixWorldInverse),n.setFromProjectionMatrix(Xl,e.coordinateSystem,e.reversedDepth);let r=this._frameExtents,o=s?s.z/r.x:1,a=s?s.w/r.y:1,l=s?s.x/r.x:0,c=s?s.y/r.y:0;e.coordinateSystem===Us||e.reversedDepth?t.set(.5*o,0,0,.5*o+l,0,.5*a,0,.5*a+c,0,0,1,0,0,0,0,1):t.set(.5*o,0,0,.5*o+l,0,.5*a,0,.5*a+c,0,0,.5,.5,0,0,0,1),t.multiply(Xl)}getViewport(e){return this._viewports[e]}getFrameExtents(){return this._frameExtents}dispose(){this.map&&this.map.dispose(),this.mapPass&&this.mapPass.dispose()}copy(e){return this.camera=e.camera.clone(),this.intensity=e.intensity,this.bias=e.bias,this.radius=e.radius,this.autoUpdate=e.autoUpdate,this.needsUpdate=e.needsUpdate,this.normalBias=e.normalBias,this.blurSamples=e.blurSamples,this.mapSize.copy(e.mapSize),this.mapType=e.mapType,this.biasNode=e.biasNode,this}clone(){return new this.constructor().copy(this)}toJSON(){let e={};return e.intensity=this.intensity,e.bias=this.bias,e.normalBias=this.normalBias,e.radius=this.radius,e.blurSamples=this.blurSamples,e.mapSize=this.mapSize.toArray(),e.mapType=this.mapType,e.camera=this.camera.toJSON(!1).object,delete e.camera.matrix,e}},No=new P,Fo=new ui,Xi=new P,Lr=class extends Yt{constructor(){super(),this.isCamera=!0,this.type="Camera",this.matrixWorldInverse=new rt,this.projectionMatrix=new rt,this.projectionMatrixInverse=new rt,this.coordinateSystem=Ui,this._reversedDepth=!1}get reversedDepth(){return this._reversedDepth}copy(e,t){return super.copy(e,t),this.matrixWorldInverse.copy(e.matrixWorldInverse),this.projectionMatrix.copy(e.projectionMatrix),this.projectionMatrixInverse.copy(e.projectionMatrixInverse),this.coordinateSystem=e.coordinateSystem,this}getWorldDirection(e){return super.getWorldDirection(e).negate()}updateMatrixWorld(e){super.updateMatrixWorld(e),this.matrixWorld.decompose(No,Fo,Xi),Xi.x===1&&Xi.y===1&&Xi.z===1?this.matrixWorldInverse.copy(this.matrixWorld).invert():this.matrixWorldInverse.compose(No,Fo,Xi.set(1,1,1)).invert()}updateWorldMatrix(e,t,n=!1){super.updateWorldMatrix(e,t,n),this.matrixWorld.decompose(No,Fo,Xi),Xi.x===1&&Xi.y===1&&Xi.z===1?this.matrixWorldInverse.copy(this.matrixWorld).invert():this.matrixWorldInverse.compose(No,Fo,Xi.set(1,1,1)).invert()}clone(){return new this.constructor().copy(this)}},En=new P,Su=new oe,bu=new oe,ti=class extends Lr{constructor(e=50,t=1,n=.1,s=2e3){super(),this.isPerspectiveCamera=!0,this.type="PerspectiveCamera",this.fov=e,this.zoom=1,this.near=n,this.far=s,this.focus=10,this.aspect=t,this.view=null,this.filmGauge=35,this.filmOffset=0,this.updateProjectionMatrix()}copy(e,t){return super.copy(e,t),this.fov=e.fov,this.zoom=e.zoom,this.near=e.near,this.far=e.far,this.focus=e.focus,this.aspect=e.aspect,this.view=e.view===null?null:Object.assign({},e.view),this.filmGauge=e.filmGauge,this.filmOffset=e.filmOffset,this}setFocalLength(e){let t=.5*this.getFilmHeight()/e;this.fov=Fs*2*Math.atan(t),this.updateProjectionMatrix()}getFocalLength(){let e=Math.tan(Cs*.5*this.fov);return .5*this.getFilmHeight()/e}getEffectiveFOV(){return Fs*2*Math.atan(Math.tan(Cs*.5*this.fov)/this.zoom)}getFilmWidth(){return this.filmGauge*Math.min(this.aspect,1)}getFilmHeight(){return this.filmGauge/Math.max(this.aspect,1)}getViewBounds(e,t,n){En.set(-1,-1,.5).applyMatrix4(this.projectionMatrixInverse),t.set(En.x,En.y).multiplyScalar(-e/En.z),En.set(1,1,.5).applyMatrix4(this.projectionMatrixInverse),n.set(En.x,En.y).multiplyScalar(-e/En.z)}getViewSize(e,t){return this.getViewBounds(e,Su,bu),t.subVectors(bu,Su)}setViewOffset(e,t,n,s,r,o){this.aspect=e/t,this.view===null&&(this.view={enabled:!0,fullWidth:1,fullHeight:1,offsetX:0,offsetY:0,width:1,height:1}),this.view.enabled=!0,this.view.fullWidth=e,this.view.fullHeight=t,this.view.offsetX=n,this.view.offsetY=s,this.view.width=r,this.view.height=o,this.updateProjectionMatrix()}clearViewOffset(){this.view!==null&&(this.view.enabled=!1),this.updateProjectionMatrix()}updateProjectionMatrix(){let e=this.near,t=e*Math.tan(Cs*.5*this.fov)/this.zoom,n=2*t,s=this.aspect*n,r=-.5*s,o=this.view;if(this.view!==null&&this.view.enabled){let l=o.fullWidth,c=o.fullHeight;r+=o.offsetX*s/l,t-=o.offsetY*n/c,s*=o.width/l,n*=o.height/c}let a=this.filmOffset;a!==0&&(r+=e*a/this.getFilmWidth()),this.projectionMatrix.makePerspective(r,r+s,t,t-n,e,this.far,this.coordinateSystem,this.reversedDepth),this.projectionMatrixInverse.copy(this.projectionMatrix).invert()}toJSON(e){let t=super.toJSON(e);return t.object.fov=this.fov,t.object.zoom=this.zoom,t.object.near=this.near,t.object.far=this.far,t.object.focus=this.focus,t.object.aspect=this.aspect,this.view!==null&&(t.object.view=Object.assign({},this.view)),t.object.filmGauge=this.filmGauge,t.object.filmOffset=this.filmOffset,t}};var $l=class extends Dr{constructor(){super(new ti(90,1,.5,500)),this.isPointLightShadow=!0}},rs=class extends Vs{constructor(e,t,n=0,s=2){super(e,t),this.isPointLight=!0,this.type="PointLight",this.distance=n,this.decay=s,this.shadow=new $l}get power(){return this.intensity*4*Math.PI}set power(e){this.intensity=e/(4*Math.PI)}dispose(){super.dispose(),this.shadow.dispose()}copy(e,t){return super.copy(e,t),this.distance=e.distance,this.decay=e.decay,this.shadow=e.shadow.clone(),this}toJSON(e){let t=super.toJSON(e);return t.object.distance=this.distance,t.object.decay=this.decay,t.object.shadow=this.shadow.toJSON(),t}},os=class extends Lr{constructor(e=-1,t=1,n=1,s=-1,r=.1,o=2e3){super(),this.isOrthographicCamera=!0,this.type="OrthographicCamera",this.zoom=1,this.view=null,this.left=e,this.right=t,this.top=n,this.bottom=s,this.near=r,this.far=o,this.updateProjectionMatrix()}copy(e,t){return super.copy(e,t),this.left=e.left,this.right=e.right,this.top=e.top,this.bottom=e.bottom,this.near=e.near,this.far=e.far,this.zoom=e.zoom,this.view=e.view===null?null:Object.assign({},e.view),this}setViewOffset(e,t,n,s,r,o){this.view===null&&(this.view={enabled:!0,fullWidth:1,fullHeight:1,offsetX:0,offsetY:0,width:1,height:1}),this.view.enabled=!0,this.view.fullWidth=e,this.view.fullHeight=t,this.view.offsetX=n,this.view.offsetY=s,this.view.width=r,this.view.height=o,this.updateProjectionMatrix()}clearViewOffset(){this.view!==null&&(this.view.enabled=!1),this.updateProjectionMatrix()}updateProjectionMatrix(){let e=(this.right-this.left)/(2*this.zoom),t=(this.top-this.bottom)/(2*this.zoom),n=(this.right+this.left)/2,s=(this.top+this.bottom)/2,r=n-e,o=n+e,a=s+t,l=s-t;if(this.view!==null&&this.view.enabled){let c=(this.right-this.left)/this.view.fullWidth/this.zoom,h=(this.top-this.bottom)/this.view.fullHeight/this.zoom;r+=c*this.view.offsetX,o=r+c*this.view.width,a-=h*this.view.offsetY,l=a-h*this.view.height}this.projectionMatrix.makeOrthographic(r,o,a,l,this.near,this.far,this.coordinateSystem,this.reversedDepth),this.projectionMatrixInverse.copy(this.projectionMatrix).invert()}toJSON(e){let t=super.toJSON(e);return t.object.zoom=this.zoom,t.object.left=this.left,t.object.right=this.right,t.object.top=this.top,t.object.bottom=this.bottom,t.object.near=this.near,t.object.far=this.far,this.view!==null&&(t.object.view=Object.assign({},this.view)),t}},Jl=class extends Dr{constructor(){super(new os(-5,5,5,-5,.5,500)),this.isDirectionalLightShadow=!0}},Gs=class extends Vs{constructor(e,t){super(e,t),this.isDirectionalLight=!0,this.type="DirectionalLight",this.position.copy(Yt.DEFAULT_UP),this.updateMatrix(),this.target=new Yt,this.shadow=new Jl}dispose(){super.dispose(),this.shadow.dispose()}copy(e){return super.copy(e),this.target=e.target.clone(),this.shadow=e.shadow.clone(),this}toJSON(e){let t=super.toJSON(e);return t.object.shadow=this.shadow.toJSON(),t.object.target=this.target.uuid,t}},Ur=class extends Vs{constructor(e,t){super(e,t),this.isAmbientLight=!0,this.type="AmbientLight"}};var Ws=class extends ut{constructor(){super(),this.isInstancedBufferGeometry=!0,this.type="InstancedBufferGeometry",this.instanceCount=1/0}copy(e){return super.copy(e),this.instanceCount=e.instanceCount,this}toJSON(){let e=super.toJSON();return e.instanceCount=this.instanceCount,e.isInstancedBufferGeometry=!0,e}};var Es=-90,As=1,Xs=class extends Yt{constructor(e,t,n){super(),this.type="CubeCamera",this.renderTarget=n,this.coordinateSystem=null,this.activeMipmapLevel=0;let s=new ti(Es,As,e,t);s.layers=this.layers,this.add(s);let r=new ti(Es,As,e,t);r.layers=this.layers,this.add(r);let o=new ti(Es,As,e,t);o.layers=this.layers,this.add(o);let a=new ti(Es,As,e,t);a.layers=this.layers,this.add(a);let l=new ti(Es,As,e,t);l.layers=this.layers,this.add(l);let c=new ti(Es,As,e,t);c.layers=this.layers,this.add(c)}updateCoordinateSystem(){let e=this.coordinateSystem,t=this.children.concat(),[n,s,r,o,a,l]=t;for(let c of t)this.remove(c);if(e===Ui)n.up.set(0,1,0),n.lookAt(1,0,0),s.up.set(0,1,0),s.lookAt(-1,0,0),r.up.set(0,0,-1),r.lookAt(0,1,0),o.up.set(0,0,1),o.lookAt(0,-1,0),a.up.set(0,1,0),a.lookAt(0,0,1),l.up.set(0,1,0),l.lookAt(0,0,-1);else if(e===Us)n.up.set(0,-1,0),n.lookAt(-1,0,0),s.up.set(0,-1,0),s.lookAt(1,0,0),r.up.set(0,0,1),r.lookAt(0,1,0),o.up.set(0,0,-1),o.lookAt(0,-1,0),a.up.set(0,-1,0),a.lookAt(0,0,1),l.up.set(0,-1,0),l.lookAt(0,0,-1);else throw new Error("THREE.CubeCamera.updateCoordinateSystem(): Invalid coordinate system: "+e);for(let c of t)this.add(c),c.updateMatrixWorld()}update(e,t){this.parent===null&&this.updateMatrixWorld();let{renderTarget:n,activeMipmapLevel:s}=this;this.coordinateSystem!==e.coordinateSystem&&(this.coordinateSystem=e.coordinateSystem,this.updateCoordinateSystem());let[r,o,a,l,c,h]=this.children,d=e.getRenderTarget(),u=e.getActiveCubeFace(),f=e.getActiveMipmapLevel(),g=e.xr.enabled;e.xr.enabled=!1;let x=n.texture.mipmapsAutoUpdate;n.texture.mipmapsAutoUpdate=!1;let m=!1;e.isWebGLRenderer===!0?m=e.state.buffers.depth.getReversed():m=e.reversedDepthBuffer,e.setRenderTarget(n,0,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(t,r),e.setRenderTarget(n,1,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(t,o),e.setRenderTarget(n,2,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(t,a),e.setRenderTarget(n,3,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(t,l),e.setRenderTarget(n,4,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(t,c),n.texture.mipmapsAutoUpdate=x,e.setRenderTarget(n,5,s),m&&e.autoClear===!1&&e.clearDepth(),e.render(t,h),e.setRenderTarget(d,u,f),e.xr.enabled=g,n.texture.needsPMREMUpdate=!0}},ua=class extends ti{constructor(e=[]){super(),this.isArrayCamera=!0,this.isMultiViewCamera=!1,this.cameras=e,this.perCameraFrustumCulled=!1}},Nr=class{constructor(){this._previousTime=0,this._currentTime=0,this._startTime=performance.now(),this._delta=0,this._elapsed=0,this._timescale=1,this._document=null,this._pageVisibilityHandler=null}connect(e){this._document=e,e.hidden!==void 0&&(this._pageVisibilityHandler=b0.bind(this),e.addEventListener("visibilitychange",this._pageVisibilityHandler,!1))}disconnect(){this._pageVisibilityHandler!==null&&(this._document.removeEventListener("visibilitychange",this._pageVisibilityHandler),this._pageVisibilityHandler=null),this._document=null}getDelta(){return this._delta/1e3}getElapsed(){return this._elapsed/1e3}getTimescale(){return this._timescale}setTimescale(e){return this._timescale=e,this}reset(){return this._currentTime=performance.now()-this._startTime,this}dispose(){this.disconnect()}update(e){return this._pageVisibilityHandler!==null&&this._document.hidden===!0?this._delta=0:(this._previousTime=this._currentTime,this._currentTime=(e!==void 0?e:performance.now())-this._startTime,this._delta=(this._currentTime-this._previousTime)*this._timescale,this._elapsed+=this._delta),this}};function b0(){this._document.hidden===!1&&this.reset()}var Tc="\\[\\]\\.:\\/",w0=new RegExp("["+Tc+"]","g"),Ec="[^"+Tc+"]",T0="[^"+Tc.replace("\\.","")+"]",E0=/((?:WC+[\/:])*)/.source.replace("WC",Ec),A0=/(WCOD+)?/.source.replace("WCOD",T0),C0=/(?:\.(WC+)(?:\[(.+)\])?)?/.source.replace("WC",Ec),R0=/\.(WC+)(?:\[(.+)\])?/.source.replace("WC",Ec),P0=new RegExp("^"+E0+A0+C0+R0+"$"),I0=["material","materials","bones","map"],Ql=class{constructor(e,t,n){let s=n||ht.parseTrackName(t);this._targetGroup=e,this._bindings=e.subscribe_(t,s)}getValue(e,t){this.bind();let n=this._targetGroup.nCachedObjects_,s=this._bindings[n];s!==void 0&&s.getValue(e,t)}setValue(e,t){let n=this._bindings;for(let s=this._targetGroup.nCachedObjects_,r=n.length;s!==r;++s)n[s].setValue(e,t)}bind(){let e=this._bindings;for(let t=this._targetGroup.nCachedObjects_,n=e.length;t!==n;++t)e[t].bind()}unbind(){let e=this._bindings;for(let t=this._targetGroup.nCachedObjects_,n=e.length;t!==n;++t)e[t].unbind()}},ht=class i{constructor(e,t,n){this.path=t,this.parsedPath=n||i.parseTrackName(t),this.node=i.findNode(e,this.parsedPath.nodeName),this.rootNode=e,this.getValue=this._getValue_unbound,this.setValue=this._setValue_unbound}static create(e,t,n){return e&&e.isAnimationObjectGroup?new i.Composite(e,t,n):new i(e,t,n)}static sanitizeNodeName(e){return e.replace(/\s/g,"_").replace(w0,"")}static parseTrackName(e){let t=P0.exec(e);if(t===null)throw new Error("THREE.PropertyBinding: Cannot parse trackName: "+e);let n={nodeName:t[2],objectName:t[3],objectIndex:t[4],propertyName:t[5],propertyIndex:t[6]},s=n.nodeName&&n.nodeName.lastIndexOf(".");if(s!==void 0&&s!==-1){let r=n.nodeName.substring(s+1);I0.indexOf(r)!==-1&&(n.nodeName=n.nodeName.substring(0,s),n.objectName=r)}if(n.propertyName===null||n.propertyName.length===0)throw new Error("THREE.PropertyBinding: can not parse propertyName from trackName: "+e);return n}static findNode(e,t){if(t===void 0||t===""||t==="."||t===-1||t===e.name||t===e.uuid)return e;if(e.skeleton){let n=e.skeleton.getBoneByName(t);if(n!==void 0)return n}if(e.children){let n=function(r){for(let o=0;o<r.length;o++){let a=r[o];if(a.name===t||a.uuid===t)return a;let l=n(a.children);if(l)return l}return null},s=n(e.children);if(s)return s}return null}_getValue_unavailable(){}_setValue_unavailable(){}_getValue_direct(e,t){e[t]=this.targetObject[this.propertyName]}_getValue_array(e,t){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)e[t++]=n[s]}_getValue_arrayElement(e,t){e[t]=this.resolvedProperty[this.propertyIndex]}_getValue_toArray(e,t){this.resolvedProperty.toArray(e,t)}_setValue_direct(e,t){this.targetObject[this.propertyName]=e[t]}_setValue_direct_setNeedsUpdate(e,t){this.targetObject[this.propertyName]=e[t],this.targetObject.needsUpdate=!0}_setValue_direct_setMatrixWorldNeedsUpdate(e,t){this.targetObject[this.propertyName]=e[t],this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_array(e,t){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=e[t++]}_setValue_array_setNeedsUpdate(e,t){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=e[t++];this.targetObject.needsUpdate=!0}_setValue_array_setMatrixWorldNeedsUpdate(e,t){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=e[t++];this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_arrayElement(e,t){this.resolvedProperty[this.propertyIndex]=e[t]}_setValue_arrayElement_setNeedsUpdate(e,t){this.resolvedProperty[this.propertyIndex]=e[t],this.targetObject.needsUpdate=!0}_setValue_arrayElement_setMatrixWorldNeedsUpdate(e,t){this.resolvedProperty[this.propertyIndex]=e[t],this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_fromArray(e,t){this.resolvedProperty.fromArray(e,t)}_setValue_fromArray_setNeedsUpdate(e,t){this.resolvedProperty.fromArray(e,t),this.targetObject.needsUpdate=!0}_setValue_fromArray_setMatrixWorldNeedsUpdate(e,t){this.resolvedProperty.fromArray(e,t),this.targetObject.matrixWorldNeedsUpdate=!0}_getValue_unbound(e,t){this.bind(),this.getValue(e,t)}_setValue_unbound(e,t){this.bind(),this.setValue(e,t)}bind(){let e=this.node,t=this.parsedPath,n=t.objectName,s=t.propertyName,r=t.propertyIndex;if(e||(e=i.findNode(this.rootNode,t.nodeName),this.node=e),this.getValue=this._getValue_unavailable,this.setValue=this._setValue_unavailable,!e){Ue("PropertyBinding: No target node found for track: "+this.path+".");return}if(n){let c=t.objectIndex;switch(n){case"materials":if(!e.material){Fe("PropertyBinding: Can not bind to material as node does not have a material.",this);return}if(!e.material.materials){Fe("PropertyBinding: Can not bind to material.materials as node.material does not have a materials array.",this);return}e=e.material.materials;break;case"bones":if(!e.skeleton){Fe("PropertyBinding: Can not bind to bones as node does not have a skeleton.",this);return}e=e.skeleton.bones;for(let h=0;h<e.length;h++)if(e[h].name===c){c=h;break}break;case"map":if("map"in e){e=e.map;break}if(!e.material){Fe("PropertyBinding: Can not bind to material as node does not have a material.",this);return}if(!e.material.map){Fe("PropertyBinding: Can not bind to material.map as node.material does not have a map.",this);return}e=e.material.map;break;default:if(e[n]===void 0){Fe("PropertyBinding: Can not bind to objectName of node undefined.",this);return}e=e[n]}if(c!==void 0){if(e[c]===void 0){Fe("PropertyBinding: Trying to bind to objectIndex of objectName, but is undefined.",this,e);return}e=e[c]}}let o=e[s];if(o===void 0){let c=t.nodeName;Fe("PropertyBinding: Trying to update property for track: "+c+"."+s+" but it wasn't found.",e);return}let a=this.Versioning.None;this.targetObject=e,e.isMaterial===!0?a=this.Versioning.NeedsUpdate:e.isObject3D===!0&&(a=this.Versioning.MatrixWorldNeedsUpdate);let l=this.BindingType.Direct;if(r!==void 0){if(s==="morphTargetInfluences"){if(!e.geometry){Fe("PropertyBinding: Can not bind to morphTargetInfluences because node does not have a geometry.",this);return}if(!e.geometry.morphAttributes){Fe("PropertyBinding: Can not bind to morphTargetInfluences because node does not have a geometry.morphAttributes.",this);return}e.morphTargetDictionary[r]!==void 0&&(r=e.morphTargetDictionary[r])}l=this.BindingType.ArrayElement,this.resolvedProperty=o,this.propertyIndex=r}else o.fromArray!==void 0&&o.toArray!==void 0?(l=this.BindingType.HasFromToArray,this.resolvedProperty=o):Array.isArray(o)?(l=this.BindingType.EntireArray,this.resolvedProperty=o):this.propertyName=s;this.getValue=this.GetterByBindingType[l],this.setValue=this.SetterByBindingTypeAndVersioning[l][a]}unbind(){this.node=null,this.getValue=this._getValue_unbound,this.setValue=this._setValue_unbound}};ht.Composite=Ql;ht.prototype.BindingType={Direct:0,EntireArray:1,ArrayElement:2,HasFromToArray:3};ht.prototype.Versioning={None:0,NeedsUpdate:1,MatrixWorldNeedsUpdate:2};ht.prototype.GetterByBindingType=[ht.prototype._getValue_direct,ht.prototype._getValue_array,ht.prototype._getValue_arrayElement,ht.prototype._getValue_toArray];ht.prototype.SetterByBindingTypeAndVersioning=[[ht.prototype._setValue_direct,ht.prototype._setValue_direct_setNeedsUpdate,ht.prototype._setValue_direct_setMatrixWorldNeedsUpdate],[ht.prototype._setValue_array,ht.prototype._setValue_array_setNeedsUpdate,ht.prototype._setValue_array_setMatrixWorldNeedsUpdate],[ht.prototype._setValue_arrayElement,ht.prototype._setValue_arrayElement_setNeedsUpdate,ht.prototype._setValue_arrayElement_setMatrixWorldNeedsUpdate],[ht.prototype._setValue_fromArray,ht.prototype._setValue_fromArray_setNeedsUpdate,ht.prototype._setValue_fromArray_setMatrixWorldNeedsUpdate]];var hb=new Float32Array(1);var W=class i{constructor(e){this.value=e}clone(){return new i(this.value.clone===void 0?this.value:this.value.clone())}};var wu=new rt,as=class{constructor(e,t,n=0,s=1/0){this.ray=new dn(e,t),this.near=n,this.far=s,this.camera=null,this.layers=new zs,this.params={Mesh:{},Line:{threshold:1},LOD:{},Points:{threshold:1},Sprite:{}}}set(e,t){this.ray.set(e,t)}setFromCamera(e,t){t.isPerspectiveCamera?(this.ray.origin.setFromMatrixPosition(t.matrixWorld),this.ray.direction.set(e.x,e.y,.5).unproject(t).sub(this.ray.origin).normalize(),this.camera=t):t.isOrthographicCamera?(this.ray.origin.set(e.x,e.y,t.projectionMatrix.elements[14]).unproject(t),this.ray.direction.set(0,0,-1).transformDirection(t.matrixWorld),this.camera=t):Fe("Raycaster: Unsupported camera type: "+t.type)}setFromXRController(e){return wu.identity().extractRotation(e.matrixWorld),this.ray.origin.setFromMatrixPosition(e.matrixWorld),this.ray.direction.set(0,0,-1).applyMatrix4(wu),this}intersectObject(e,t=!0,n=[]){return ec(e,this,n,t),n.sort(Tu),n}intersectObjects(e,t=!0,n=[]){for(let s=0,r=e.length;s<r;s++)ec(e[s],this,n,t);return n.sort(Tu),n}};function Tu(i,e){return i.distance-e.distance}function ec(i,e,t,n){let s=!0;if(i.layers.test(e.layers)&&i.raycast(e,t)===!1&&(s=!1),s===!0&&n===!0){let r=i.children;for(let o=0,a=r.length;o<a;o++)ec(r[o],e,t,!0)}}var Vi=class{constructor(e=!0){this.autoStart=e,this.startTime=0,this.oldTime=0,this.elapsedTime=0,this.running=!1,Ue("Clock: This module has been deprecated. Please use THREE.Timer instead.")}start(){this.startTime=performance.now(),this.oldTime=this.startTime,this.elapsedTime=0,this.running=!0}stop(){this.getElapsedTime(),this.running=!1,this.autoStart=!1}getElapsedTime(){return this.getDelta(),this.elapsedTime}getDelta(){let e=0;if(this.autoStart&&!this.running)return this.start(),0;if(this.running){let t=performance.now();e=(t-this.oldTime)/1e3,this.oldTime=t,this.elapsedTime+=e}return e}},qs=class{constructor(e=1,t=0,n=0){this.radius=e,this.phi=t,this.theta=n}set(e,t,n){return this.radius=e,this.phi=t,this.theta=n,this}copy(e){return this.radius=e.radius,this.phi=e.phi,this.theta=e.theta,this}makeSafe(){return this.phi=Ze(this.phi,1e-6,Math.PI-1e-6),this}setFromVector3(e){return this.setFromCartesianCoords(e.x,e.y,e.z)}setFromCartesianCoords(e,t,n){return this.radius=Math.sqrt(e*e+t*t+n*n),this.radius===0?(this.theta=0,this.phi=0):(this.theta=Math.atan2(e,n),this.phi=Math.acos(Ze(t/this.radius,-1,1))),this}clone(){return new this.constructor().copy(this)}};var tc=class{static{this.prototype.isMatrix2=!0}constructor(e,t,n,s){this.elements=[1,0,0,1],e!==void 0&&this.set(e,t,n,s)}identity(){return this.set(1,0,0,1),this}fromArray(e,t=0){for(let n=0;n<4;n++)this.elements[n]=e[n+t];return this}set(e,t,n,s){let r=this.elements;return r[0]=e,r[2]=t,r[1]=n,r[3]=s,this}};var Fr=class extends Hi{constructor(e,t=null){super(),this.object=e,this.domElement=t,this.enabled=!0,this.state=-1,this.keys={},this.mouseButtons={LEFT:null,MIDDLE:null,RIGHT:null},this.touches={ONE:null,TWO:null}}connect(e){this.domElement!==null&&this.disconnect(),this.domElement=e}disconnect(){}dispose(){}update(){}};function Ac(i,e,t,n){let s=D0(n);switch(t){case fc:return i*e;case Wr:return i*e/s.components*s.byteLength;case ya:return i*e/s.components*s.byteLength;case Hn:return i*e*2/s.components*s.byteLength;case _a:return i*e*2/s.components*s.byteLength;case pc:return i*e*3/s.components*s.byteLength;case Ci:return i*e*4/s.components*s.byteLength;case Ma:return i*e*4/s.components*s.byteLength;case Xr:case qr:return Math.floor((i+3)/4)*Math.floor((e+3)/4)*8;case Yr:case Zr:return Math.floor((i+3)/4)*Math.floor((e+3)/4)*16;case ba:case Ta:return Math.max(i,16)*Math.max(e,8)/4;case Sa:case wa:return Math.max(i,8)*Math.max(e,8)/2;case Ea:case Aa:case Ra:case Pa:return Math.floor((i+3)/4)*Math.floor((e+3)/4)*8;case Ca:case Kr:case Ia:return Math.floor((i+3)/4)*Math.floor((e+3)/4)*16;case Da:return Math.floor((i+3)/4)*Math.floor((e+3)/4)*16;case La:return Math.floor((i+4)/5)*Math.floor((e+3)/4)*16;case Ua:return Math.floor((i+4)/5)*Math.floor((e+4)/5)*16;case Na:return Math.floor((i+5)/6)*Math.floor((e+4)/5)*16;case Fa:return Math.floor((i+5)/6)*Math.floor((e+5)/6)*16;case ka:return Math.floor((i+7)/8)*Math.floor((e+4)/5)*16;case za:return Math.floor((i+7)/8)*Math.floor((e+5)/6)*16;case Oa:return Math.floor((i+7)/8)*Math.floor((e+7)/8)*16;case Ba:return Math.floor((i+9)/10)*Math.floor((e+4)/5)*16;case Ha:return Math.floor((i+9)/10)*Math.floor((e+5)/6)*16;case Va:return Math.floor((i+9)/10)*Math.floor((e+7)/8)*16;case Ga:return Math.floor((i+9)/10)*Math.floor((e+9)/10)*16;case Wa:return Math.floor((i+11)/12)*Math.floor((e+9)/10)*16;case Xa:return Math.floor((i+11)/12)*Math.floor((e+11)/12)*16;case qa:case Ya:case Za:return Math.ceil(i/4)*Math.ceil(e/4)*16;case Ka:case ja:return Math.ceil(i/4)*Math.ceil(e/4)*8;case jr:case $a:return Math.ceil(i/4)*Math.ceil(e/4)*16}throw new Error(`Unable to determine texture byte length for ${t} format.`)}function D0(i){switch(i){case ii:case cc:return{byteLength:1,components:1};case $s:case hc:case Ut:return{byteLength:2,components:1};case va:case xa:return{byteLength:2,components:4};case Gi:case ga:case Wi:return{byteLength:4,components:1};case uc:case dc:return{byteLength:4,components:3}}throw new Error(`THREE.TextureUtils: Unknown texture type ${i}.`)}typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("register",{detail:{revision:"187"}}));typeof window<"u"&&(window.__THREE__?Ue("WARNING: Multiple instances of Three.js being imported."):window.__THREE__="187");function Dd(){let i=null,e=!1,t=null,n=null;function s(r,o){n=i.requestAnimationFrame(s),t(r,o)}return{start:function(){e!==!0&&t!==null&&i!==null&&(n=i.requestAnimationFrame(s),e=!0)},stop:function(){i!==null&&i.cancelAnimationFrame(n),e=!1},setAnimationLoop:function(r){t=r},setContext:function(r){i=r}}}function L0(i){let e=new WeakMap;function t(a,l){let c=a.array,h=a.usage,d=c.byteLength,u=i.createBuffer();i.bindBuffer(l,u),i.bufferData(l,c,h),a.onUploadCallback();let f;if(c instanceof Float32Array)f=i.FLOAT;else if(typeof Float16Array<"u"&&c instanceof Float16Array)f=i.HALF_FLOAT;else if(c instanceof Uint16Array)a.isFloat16BufferAttribute?f=i.HALF_FLOAT:f=i.UNSIGNED_SHORT;else if(c instanceof Int16Array)f=i.SHORT;else if(c instanceof Uint32Array)f=i.UNSIGNED_INT;else if(c instanceof Int32Array)f=i.INT;else if(c instanceof Int8Array)f=i.BYTE;else if(c instanceof Uint8Array)f=i.UNSIGNED_BYTE;else if(c instanceof Uint8ClampedArray)f=i.UNSIGNED_BYTE;else throw new Error("THREE.WebGLAttributes: Unsupported buffer data format: "+c);return{buffer:u,type:f,bytesPerElement:c.BYTES_PER_ELEMENT,version:a.version,size:d}}function n(a,l,c){let h=l.array,d=l.updateRanges;if(i.bindBuffer(c,a),d.length===0)i.bufferSubData(c,0,h);else{d.sort((f,g)=>f.start-g.start);let u=0;for(let f=1;f<d.length;f++){let g=d[u],x=d[f];x.start<=g.start+g.count+1?g.count=Math.max(g.count,x.start+x.count-g.start):(++u,d[u]=x)}d.length=u+1;for(let f=0,g=d.length;f<g;f++){let x=d[f];i.bufferSubData(c,x.start*h.BYTES_PER_ELEMENT,h,x.start,x.count)}l.clearUpdateRanges()}l.onUploadCallback()}function s(a){return a.isInterleavedBufferAttribute&&(a=a.data),e.get(a)}function r(a){a.isInterleavedBufferAttribute&&(a=a.data);let l=e.get(a);l&&(i.deleteBuffer(l.buffer),e.delete(a))}function o(a,l){if(a.isInterleavedBufferAttribute&&(a=a.data),a.isGLBufferAttribute){let h=e.get(a);(!h||h.version<a.version)&&e.set(a,{buffer:a.buffer,type:a.type,bytesPerElement:a.elementSize,version:a.version});return}let c=e.get(a);if(c===void 0)e.set(a,t(a,l));else if(c.version<a.version){if(c.size!==a.array.byteLength)throw new Error("THREE.WebGLAttributes: The size of the buffer attribute's array buffer does not match the original size. Resizing buffer attributes is not supported.");n(c.buffer,a,l),c.version=a.version}}return{get:s,remove:r,update:o}}var U0=`#ifdef USE_ALPHAHASH
	if ( diffuseColor.a < getAlphaHashThreshold( vPosition ) ) discard;
#endif`,N0=`#ifdef USE_ALPHAHASH
	const float ALPHA_HASH_SCALE = 0.05;
	float hash2D( vec2 value ) {
		return fract( 1.0e4 * sin( 17.0 * value.x + 0.1 * value.y ) * ( 0.1 + abs( sin( 13.0 * value.y + value.x ) ) ) );
	}
	float hash3D( vec3 value ) {
		return hash2D( vec2( hash2D( value.xy ), value.z ) );
	}
	float getAlphaHashThreshold( vec3 position ) {
		float maxDeriv = max(
			length( dFdx( position.xyz ) ),
			length( dFdy( position.xyz ) )
		);
		float pixScale = 1.0 / ( ALPHA_HASH_SCALE * maxDeriv );
		vec2 pixScales = vec2(
			exp2( floor( log2( pixScale ) ) ),
			exp2( ceil( log2( pixScale ) ) )
		);
		vec2 alpha = vec2(
			hash3D( floor( pixScales.x * position.xyz ) ),
			hash3D( floor( pixScales.y * position.xyz ) )
		);
		float lerpFactor = fract( log2( pixScale ) );
		float x = ( 1.0 - lerpFactor ) * alpha.x + lerpFactor * alpha.y;
		float a = min( lerpFactor, 1.0 - lerpFactor );
		vec3 cases = vec3(
			x * x / ( 2.0 * a * ( 1.0 - a ) ),
			( x - 0.5 * a ) / ( 1.0 - a ),
			1.0 - ( ( 1.0 - x ) * ( 1.0 - x ) / ( 2.0 * a * ( 1.0 - a ) ) )
		);
		float threshold = ( x < ( 1.0 - a ) )
			? ( ( x < a ) ? cases.x : cases.y )
			: cases.z;
		return clamp( threshold , 1.0e-6, 1.0 );
	}
#endif`,F0=`#ifdef USE_ALPHAMAP
	diffuseColor.a *= texture2D( alphaMap, vAlphaMapUv ).g;
#endif`,k0=`#ifdef USE_ALPHAMAP
	uniform sampler2D alphaMap;
#endif`,z0=`#ifdef USE_ALPHATEST
	#ifdef ALPHA_TO_COVERAGE
	diffuseColor.a = smoothstep( alphaTest, alphaTest + fwidth( diffuseColor.a ), diffuseColor.a );
	if ( diffuseColor.a == 0.0 ) discard;
	#else
	if ( diffuseColor.a < alphaTest ) discard;
	#endif
#endif`,O0=`#ifdef USE_ALPHATEST
	uniform float alphaTest;
#endif`,B0=`#ifdef USE_AOMAP
	float ambientOcclusion = ( texture2D( aoMap, vAoMapUv ).r - 1.0 ) * aoMapIntensity + 1.0;
	reflectedLight.indirectDiffuse *= ambientOcclusion;
	#if defined( USE_CLEARCOAT ) 
		clearcoatSpecularIndirect *= ambientOcclusion;
	#endif
	#if defined( USE_SHEEN ) 
		sheenSpecularIndirect *= ambientOcclusion;
	#endif
	#if defined( USE_ENVMAP ) && defined( STANDARD )
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		reflectedLight.indirectSpecular *= computeSpecularOcclusion( dotNV, ambientOcclusion, material.roughness );
	#endif
#endif`,H0=`#ifdef USE_AOMAP
	uniform sampler2D aoMap;
	uniform float aoMapIntensity;
#endif`,V0=`#ifdef USE_BATCHING
	#if ! defined( GL_ANGLE_multi_draw )
	#define gl_DrawID _gl_DrawID
	uniform int _gl_DrawID;
	#endif
	uniform highp sampler2D batchingTexture;
	uniform highp usampler2D batchingIdTexture;
	mat4 getBatchingMatrix( const in float i ) {
		int size = textureSize( batchingTexture, 0 ).x;
		int j = int( i ) * 4;
		int x = j % size;
		int y = j / size;
		vec4 v1 = texelFetch( batchingTexture, ivec2( x, y ), 0 );
		vec4 v2 = texelFetch( batchingTexture, ivec2( x + 1, y ), 0 );
		vec4 v3 = texelFetch( batchingTexture, ivec2( x + 2, y ), 0 );
		vec4 v4 = texelFetch( batchingTexture, ivec2( x + 3, y ), 0 );
		return mat4( v1, v2, v3, v4 );
	}
	float getIndirectIndex( const in int i ) {
		int size = textureSize( batchingIdTexture, 0 ).x;
		int x = i % size;
		int y = i / size;
		return float( texelFetch( batchingIdTexture, ivec2( x, y ), 0 ).r );
	}
#endif
#ifdef USE_BATCHING_COLOR
	uniform sampler2D batchingColorTexture;
	vec4 getBatchingColor( const in float i ) {
		int size = textureSize( batchingColorTexture, 0 ).x;
		int j = int( i );
		int x = j % size;
		int y = j / size;
		return texelFetch( batchingColorTexture, ivec2( x, y ), 0 );
	}
#endif`,G0=`#ifdef USE_BATCHING
	mat4 batchingMatrix = getBatchingMatrix( getIndirectIndex( gl_DrawID ) );
#endif`,W0=`vec3 transformed = vec3( position );
#ifdef USE_ALPHAHASH
	vPosition = vec3( position );
#endif`,X0=`vec3 objectNormal = vec3( normal );
#ifdef USE_TANGENT
	vec3 objectTangent = vec3( tangent.xyz );
#endif`,q0=`float G_BlinnPhong_Implicit( ) {
	return 0.25;
}
float D_BlinnPhong( const in float shininess, const in float dotNH ) {
	return RECIPROCAL_PI * ( shininess * 0.5 + 1.0 ) * pow( dotNH, shininess );
}
vec3 BRDF_BlinnPhong( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in vec3 specularColor, const in float shininess ) {
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNH = saturate( dot( normal, halfDir ) );
	float dotVH = saturate( dot( viewDir, halfDir ) );
	vec3 F = F_Schlick( specularColor, 1.0, dotVH );
	float G = G_BlinnPhong_Implicit( );
	float D = D_BlinnPhong( shininess, dotNH );
	return F * ( G * D );
} // validated`,Y0=`#ifdef USE_IRIDESCENCE
	const mat3 XYZ_TO_REC709 = mat3(
		 3.2404542, -0.9692660,  0.0556434,
		-1.5371385,  1.8760108, -0.2040259,
		-0.4985314,  0.0415560,  1.0572252
	);
	vec3 Fresnel0ToIor( vec3 fresnel0 ) {
		vec3 sqrtF0 = sqrt( fresnel0 );
		return ( vec3( 1.0 ) + sqrtF0 ) / ( vec3( 1.0 ) - sqrtF0 );
	}
	vec3 IorToFresnel0( vec3 transmittedIor, float incidentIor ) {
		return pow2( ( transmittedIor - vec3( incidentIor ) ) / ( transmittedIor + vec3( incidentIor ) ) );
	}
	float IorToFresnel0( float transmittedIor, float incidentIor ) {
		return pow2( ( transmittedIor - incidentIor ) / ( transmittedIor + incidentIor ));
	}
	vec3 evalSensitivity( float OPD, vec3 shift ) {
		float phase = 2.0 * PI * OPD * 1.0e-9;
		vec3 val = vec3( 5.4856e-13, 4.4201e-13, 5.2481e-13 );
		vec3 pos = vec3( 1.6810e+06, 1.7953e+06, 2.2084e+06 );
		vec3 var = vec3( 4.3278e+09, 9.3046e+09, 6.6121e+09 );
		vec3 xyz = val * sqrt( 2.0 * PI * var ) * cos( pos * phase + shift ) * exp( - pow2( phase ) * var );
		xyz.x += 9.7470e-14 * sqrt( 2.0 * PI * 4.5282e+09 ) * cos( 2.2399e+06 * phase + shift[ 0 ] ) * exp( - 4.5282e+09 * pow2( phase ) );
		xyz /= 1.0685e-7;
		vec3 rgb = XYZ_TO_REC709 * xyz;
		return rgb;
	}
	vec3 evalIridescence( float outsideIOR, float eta2, float cosTheta1, float thinFilmThickness, vec3 baseF0 ) {
		vec3 I;
		float iridescenceIOR = mix( outsideIOR, eta2, smoothstep( 0.0, 0.03, thinFilmThickness ) );
		float sinTheta2Sq = pow2( outsideIOR / iridescenceIOR ) * ( 1.0 - pow2( cosTheta1 ) );
		float cosTheta2Sq = 1.0 - sinTheta2Sq;
		if ( cosTheta2Sq < 0.0 ) {
			return vec3( 1.0 );
		}
		float cosTheta2 = sqrt( cosTheta2Sq );
		float R0 = IorToFresnel0( iridescenceIOR, outsideIOR );
		float R12 = F_Schlick( R0, 1.0, cosTheta1 );
		float T121 = 1.0 - R12;
		float phi12 = 0.0;
		if ( iridescenceIOR < outsideIOR ) phi12 = PI;
		float phi21 = PI - phi12;
		vec3 baseIOR = Fresnel0ToIor( clamp( baseF0, 0.0, 0.9999 ) );		vec3 R1 = IorToFresnel0( baseIOR, iridescenceIOR );
		vec3 R23 = F_Schlick( R1, 1.0, cosTheta2 );
		vec3 phi23 = vec3( 0.0 );
		if ( baseIOR[ 0 ] < iridescenceIOR ) phi23[ 0 ] = PI;
		if ( baseIOR[ 1 ] < iridescenceIOR ) phi23[ 1 ] = PI;
		if ( baseIOR[ 2 ] < iridescenceIOR ) phi23[ 2 ] = PI;
		float OPD = 2.0 * iridescenceIOR * thinFilmThickness * cosTheta2;
		vec3 phi = vec3( phi21 ) + phi23;
		vec3 R123 = clamp( R12 * R23, 1e-5, 0.9999 );
		vec3 r123 = sqrt( R123 );
		vec3 Rs = pow2( T121 ) * R23 / ( vec3( 1.0 ) - R123 );
		vec3 C0 = R12 + Rs;
		I = C0;
		vec3 Cm = Rs - T121;
		for ( int m = 1; m <= 2; ++ m ) {
			Cm *= r123;
			vec3 Sm = 2.0 * evalSensitivity( float( m ) * OPD, float( m ) * phi );
			I += Cm * Sm;
		}
		return max( I, vec3( 0.0 ) );
	}
#endif`,Z0=`#ifdef USE_BUMPMAP
	uniform sampler2D bumpMap;
	uniform float bumpScale;
	vec2 dHdxy_fwd() {
		vec2 dSTdx = dFdx( vBumpMapUv );
		vec2 dSTdy = dFdy( vBumpMapUv );
		float Hll = bumpScale * texture2D( bumpMap, vBumpMapUv ).x;
		float dBx = bumpScale * texture2D( bumpMap, vBumpMapUv + dSTdx ).x - Hll;
		float dBy = bumpScale * texture2D( bumpMap, vBumpMapUv + dSTdy ).x - Hll;
		return vec2( dBx, dBy );
	}
	vec3 perturbNormalArb( vec3 surf_pos, vec3 surf_norm, vec2 dHdxy, float faceDirection ) {
		vec3 vSigmaX = normalize( dFdx( surf_pos.xyz ) );
		vec3 vSigmaY = normalize( dFdy( surf_pos.xyz ) );
		vec3 vN = surf_norm;
		vec3 R1 = cross( vSigmaY, vN );
		vec3 R2 = cross( vN, vSigmaX );
		float fDet = dot( vSigmaX, R1 ) * faceDirection;
		vec3 vGrad = sign( fDet ) * ( dHdxy.x * R1 + dHdxy.y * R2 );
		return normalize( abs( fDet ) * surf_norm - vGrad );
	}
#endif`,K0=`#if NUM_CLIPPING_PLANES > 0
	vec4 plane;
	#ifdef ALPHA_TO_COVERAGE
		float distanceToPlane, distanceGradient;
		float clipOpacity = 1.0;
		#pragma unroll_loop_start
		for ( int i = 0; i < UNION_CLIPPING_PLANES; i ++ ) {
			plane = clippingPlanes[ i ];
			distanceToPlane = - dot( vClipPosition, plane.xyz ) + plane.w;
			distanceGradient = fwidth( distanceToPlane ) / 2.0;
			clipOpacity *= smoothstep( - distanceGradient, distanceGradient, distanceToPlane );
			if ( clipOpacity == 0.0 ) discard;
		}
		#pragma unroll_loop_end
		#if UNION_CLIPPING_PLANES < NUM_CLIPPING_PLANES
			float unionClipOpacity = 1.0;
			#pragma unroll_loop_start
			for ( int i = UNION_CLIPPING_PLANES; i < NUM_CLIPPING_PLANES; i ++ ) {
				plane = clippingPlanes[ i ];
				distanceToPlane = - dot( vClipPosition, plane.xyz ) + plane.w;
				distanceGradient = fwidth( distanceToPlane ) / 2.0;
				unionClipOpacity *= 1.0 - smoothstep( - distanceGradient, distanceGradient, distanceToPlane );
			}
			#pragma unroll_loop_end
			clipOpacity *= 1.0 - unionClipOpacity;
		#endif
		diffuseColor.a *= clipOpacity;
		if ( diffuseColor.a == 0.0 ) discard;
	#else
		#pragma unroll_loop_start
		for ( int i = 0; i < UNION_CLIPPING_PLANES; i ++ ) {
			plane = clippingPlanes[ i ];
			if ( dot( vClipPosition, plane.xyz ) > plane.w ) discard;
		}
		#pragma unroll_loop_end
		#if UNION_CLIPPING_PLANES < NUM_CLIPPING_PLANES
			bool clipped = true;
			#pragma unroll_loop_start
			for ( int i = UNION_CLIPPING_PLANES; i < NUM_CLIPPING_PLANES; i ++ ) {
				plane = clippingPlanes[ i ];
				clipped = ( dot( vClipPosition, plane.xyz ) > plane.w ) && clipped;
			}
			#pragma unroll_loop_end
			if ( clipped ) discard;
		#endif
	#endif
#endif`,j0=`#if NUM_CLIPPING_PLANES > 0
	varying vec3 vClipPosition;
	uniform vec4 clippingPlanes[ NUM_CLIPPING_PLANES ];
#endif`,$0=`#if NUM_CLIPPING_PLANES > 0
	varying vec3 vClipPosition;
#endif`,J0=`#if NUM_CLIPPING_PLANES > 0
	vClipPosition = - mvPosition.xyz;
#endif`,Q0=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
	diffuseColor *= vColor;
#endif`,ev=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
	varying vec4 vColor;
#endif`,tv=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA ) || defined( USE_INSTANCING_COLOR ) || defined( USE_BATCHING_COLOR )
	varying vec4 vColor;
#endif`,iv=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA ) || defined( USE_INSTANCING_COLOR ) || defined( USE_BATCHING_COLOR )
	vColor = vec4( 1.0 );
#endif
#ifdef USE_COLOR_ALPHA
	vColor *= color;
#elif defined( USE_COLOR )
	vColor.rgb *= color;
#endif
#ifdef USE_INSTANCING_COLOR
	vColor.rgb *= instanceColor.rgb;
#endif
#ifdef USE_BATCHING_COLOR
	vColor *= getBatchingColor( getIndirectIndex( gl_DrawID ) );
#endif`,nv=`#define PI 3.141592653589793
#define PI2 6.283185307179586
#define PI_HALF 1.5707963267948966
#define RECIPROCAL_PI 0.3183098861837907
#define RECIPROCAL_PI2 0.15915494309189535
#define EPSILON 1e-6
#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
#define whiteComplement( a ) ( 1.0 - saturate( a ) )
float pow2( const in float x ) { return x*x; }
vec3 pow2( const in vec3 x ) { return x*x; }
float pow3( const in float x ) { return x*x*x; }
float pow4( const in float x ) { float x2 = x*x; return x2*x2; }
float max3( const in vec3 v ) { return max( max( v.x, v.y ), v.z ); }
float average( const in vec3 v ) { return dot( v, vec3( 0.3333333 ) ); }
highp float rand( const in vec2 uv ) {
	const highp float a = 12.9898, b = 78.233, c = 43758.5453;
	highp float dt = dot( uv.xy, vec2( a,b ) ), sn = mod( dt, PI );
	return fract( sin( sn ) * c );
}
#ifdef HIGH_PRECISION
	float precisionSafeLength( vec3 v ) { return length( v ); }
#else
	float precisionSafeLength( vec3 v ) {
		float maxComponent = max3( abs( v ) );
		return length( v / maxComponent ) * maxComponent;
	}
#endif
struct IncidentLight {
	vec3 color;
	vec3 direction;
	bool visible;
};
struct ReflectedLight {
	vec3 directDiffuse;
	vec3 directSpecular;
	vec3 indirectDiffuse;
	vec3 indirectSpecular;
};
#ifdef USE_ALPHAHASH
	varying vec3 vPosition;
#endif
vec3 transformDirection( in vec3 dir, in mat4 matrix ) {
	return normalize( ( matrix * vec4( dir, 0.0 ) ).xyz );
}
#define inverseTransformDirection transformDirectionByInverseViewMatrix
vec3 transformNormalByInverseViewMatrix( in vec3 normal, in mat4 viewMatrix ) {
	return normalize( ( vec4( normal, 0.0 ) * viewMatrix ).xyz );
}
vec3 transformDirectionByInverseViewMatrix( in vec3 dir, in mat4 viewMatrix ) {
	return normalize( ( vec4( dir, 0.0 ) * viewMatrix ).xyz );
}
bool isPerspectiveMatrix( mat4 m ) {
	return m[ 2 ][ 3 ] == - 1.0;
}
vec2 equirectUv( in vec3 dir ) {
	float u = atan( dir.z, dir.x ) * RECIPROCAL_PI2 + 0.5;
	float v = asin( clamp( dir.y, - 1.0, 1.0 ) ) * RECIPROCAL_PI + 0.5;
	return vec2( u, v );
}
vec3 BRDF_Lambert( const in vec3 diffuseColor ) {
	return RECIPROCAL_PI * diffuseColor;
}
vec3 F_Schlick( const in vec3 f0, const in float f90, const in float dotVH ) {
	float fresnel = exp2( ( - 5.55473 * dotVH - 6.98316 ) * dotVH );
	return f0 * ( 1.0 - fresnel ) + ( f90 * fresnel );
}
float F_Schlick( const in float f0, const in float f90, const in float dotVH ) {
	float fresnel = exp2( ( - 5.55473 * dotVH - 6.98316 ) * dotVH );
	return f0 * ( 1.0 - fresnel ) + ( f90 * fresnel );
} // validated`,sv=`vec3 transformedNormal = objectNormal;
#ifdef USE_TANGENT
	vec3 transformedTangent = objectTangent;
#endif
#ifdef USE_BATCHING
	mat3 bm = mat3( batchingMatrix );
	transformedNormal /= vec3( dot( bm[ 0 ], bm[ 0 ] ), dot( bm[ 1 ], bm[ 1 ] ), dot( bm[ 2 ], bm[ 2 ] ) );
	transformedNormal = bm * transformedNormal;
	#ifdef USE_TANGENT
		transformedTangent = bm * transformedTangent;
	#endif
#endif
#ifdef USE_INSTANCING
	mat3 im = mat3( instanceMatrix );
	transformedNormal /= vec3( dot( im[ 0 ], im[ 0 ] ), dot( im[ 1 ], im[ 1 ] ), dot( im[ 2 ], im[ 2 ] ) );
	transformedNormal = im * transformedNormal;
	#ifdef USE_TANGENT
		transformedTangent = im * transformedTangent;
	#endif
#endif
transformedNormal = normalMatrix * transformedNormal;
#ifdef FLIP_SIDED
	transformedNormal = - transformedNormal;
#endif
#ifdef USE_TANGENT
	transformedTangent = ( modelViewMatrix * vec4( transformedTangent, 0.0 ) ).xyz;
#endif`,rv=`#ifdef USE_DISPLACEMENTMAP
	uniform sampler2D displacementMap;
	uniform float displacementScale;
	uniform float displacementBias;
#endif`,ov=`#ifdef USE_DISPLACEMENTMAP
	transformed += normalize( objectNormal ) * ( texture2D( displacementMap, vDisplacementMapUv ).x * displacementScale + displacementBias );
#endif`,av=`#ifdef USE_EMISSIVEMAP
	vec4 emissiveColor = texture2D( emissiveMap, vEmissiveMapUv );
	#ifdef DECODE_VIDEO_TEXTURE_EMISSIVE
		emissiveColor = sRGBTransferEOTF( emissiveColor );
	#endif
	totalEmissiveRadiance *= emissiveColor.rgb;
#endif`,lv=`#ifdef USE_EMISSIVEMAP
	uniform sampler2D emissiveMap;
#endif`,cv="gl_FragColor = linearToOutputTexel( gl_FragColor );",hv=`vec4 LinearTransferOETF( in vec4 value ) {
	return value;
}
vec4 sRGBTransferEOTF( in vec4 value ) {
	return vec4( mix( pow( value.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), value.rgb * 0.0773993808, vec3( lessThanEqual( value.rgb, vec3( 0.04045 ) ) ) ), value.a );
}
vec4 sRGBTransferOETF( in vec4 value ) {
	return vec4( mix( pow( value.rgb, vec3( 0.41666 ) ) * 1.055 - vec3( 0.055 ), value.rgb * 12.92, vec3( lessThanEqual( value.rgb, vec3( 0.0031308 ) ) ) ), value.a );
}`,uv=`#ifdef USE_ENVMAP
	#ifdef ENV_WORLDPOS
		vec3 cameraToFrag;
		if ( isOrthographic ) {
			cameraToFrag = normalize( vec3( - viewMatrix[ 0 ][ 2 ], - viewMatrix[ 1 ][ 2 ], - viewMatrix[ 2 ][ 2 ] ) );
		} else {
			cameraToFrag = normalize( vWorldPosition - cameraPosition );
		}
		vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
		#ifdef ENVMAP_MODE_REFLECTION
			vec3 reflectVec = reflect( cameraToFrag, worldNormal );
		#else
			vec3 reflectVec = refract( cameraToFrag, worldNormal, refractionRatio );
		#endif
	#else
		vec3 reflectVec = vReflect;
	#endif
	#ifdef ENVMAP_TYPE_CUBE
		vec4 envColor = textureCube( envMap, envMapRotation * reflectVec );
		#ifdef ENVMAP_BLENDING_MULTIPLY
			outgoingLight = mix( outgoingLight, outgoingLight * envColor.xyz, specularStrength * reflectivity );
		#elif defined( ENVMAP_BLENDING_MIX )
			outgoingLight = mix( outgoingLight, envColor.xyz, specularStrength * reflectivity );
		#elif defined( ENVMAP_BLENDING_ADD )
			outgoingLight += envColor.xyz * specularStrength * reflectivity;
		#endif
	#endif
#endif`,dv=`#ifdef USE_ENVMAP
	uniform float envMapIntensity;
	uniform mat3 envMapRotation;
	uniform samplerCube envMap;
	#ifdef ENVMAP_TYPE_PMREM
		float roughnessToMip( const in float roughness ) {
			float r = clamp( roughness, 0.0, 1.0 );
			return ENVMAP_MAX_LOD * r * ( 2.0 - r );
		}
	#endif
#endif`,fv=`#ifdef USE_ENVMAP
	uniform float reflectivity;
	#if defined( USE_BUMPMAP ) || defined( USE_NORMALMAP ) || defined( PHONG ) || defined( LAMBERT )
		#define ENV_WORLDPOS
	#endif
	#ifdef ENV_WORLDPOS
		varying vec3 vWorldPosition;
		uniform float refractionRatio;
	#else
		varying vec3 vReflect;
	#endif
#endif`,pv=`#ifdef USE_ENVMAP
	#if defined( USE_BUMPMAP ) || defined( USE_NORMALMAP ) || defined( PHONG ) || defined( LAMBERT )
		#define ENV_WORLDPOS
	#endif
	#ifdef ENV_WORLDPOS
		
		varying vec3 vWorldPosition;
	#else
		varying vec3 vReflect;
		uniform float refractionRatio;
	#endif
#endif`,mv=`#ifdef USE_ENVMAP
	#ifdef ENV_WORLDPOS
		vWorldPosition = worldPosition.xyz;
	#else
		vec3 cameraToVertex;
		if ( isOrthographic ) {
			cameraToVertex = normalize( vec3( - viewMatrix[ 0 ][ 2 ], - viewMatrix[ 1 ][ 2 ], - viewMatrix[ 2 ][ 2 ] ) );
		} else {
			cameraToVertex = normalize( worldPosition.xyz - cameraPosition );
		}
		vec3 worldNormal = transformNormalByInverseViewMatrix( transformedNormal, viewMatrix );
		#ifdef ENVMAP_MODE_REFLECTION
			vReflect = reflect( cameraToVertex, worldNormal );
		#else
			vReflect = refract( cameraToVertex, worldNormal, refractionRatio );
		#endif
	#endif
#endif`,gv=`#ifdef USE_FOG
	vFogDepth = - mvPosition.z;
#endif`,vv=`#ifdef USE_FOG
	varying float vFogDepth;
#endif`,xv=`#ifdef USE_FOG
	#ifdef FOG_EXP2
		float fogFactor = 1.0 - exp( - fogDensity * fogDensity * vFogDepth * vFogDepth );
	#else
		float fogFactor = smoothstep( fogNear, fogFar, vFogDepth );
	#endif
	gl_FragColor.rgb = mix( gl_FragColor.rgb, fogColor, fogFactor );
#endif`,yv=`#ifdef USE_FOG
	uniform vec3 fogColor;
	varying float vFogDepth;
	#ifdef FOG_EXP2
		uniform float fogDensity;
	#else
		uniform float fogNear;
		uniform float fogFar;
	#endif
#endif`,_v=`#ifdef USE_GRADIENTMAP
	uniform sampler2D gradientMap;
#endif
vec3 getGradientIrradiance( vec3 normal, vec3 lightDirection ) {
	float dotNL = dot( normal, lightDirection );
	vec2 coord = vec2( dotNL * 0.5 + 0.5, 0.0 );
	#ifdef USE_GRADIENTMAP
		return vec3( texture2D( gradientMap, coord ).r );
	#else
		vec2 fw = fwidth( coord ) * 0.5;
		return mix( vec3( 0.7 ), vec3( 1.0 ), smoothstep( 0.7 - fw.x, 0.7 + fw.x, coord.x ) );
	#endif
}`,Mv=`#ifdef USE_LIGHTMAP
	uniform sampler2D lightMap;
	uniform float lightMapIntensity;
#endif`,Sv=`LambertMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.specularStrength = specularStrength;`,bv=`varying vec3 vViewPosition;
struct LambertMaterial {
	vec3 diffuseColor;
	float specularStrength;
};
void RE_Direct_Lambert( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
void RE_IndirectDiffuse_Lambert( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_Lambert
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Lambert`,wv=`uniform bool receiveShadow;
uniform vec3 ambientLightColor;
#if defined( USE_LIGHT_PROBES )
	uniform vec3 lightProbe[ 9 ];
#endif
vec3 shGetIrradianceAt( in vec3 normal, in vec3 shCoefficients[ 9 ] ) {
	float x = normal.x, y = normal.y, z = normal.z;
	vec3 result = shCoefficients[ 0 ] * 0.886227;
	result += shCoefficients[ 1 ] * 2.0 * 0.511664 * y;
	result += shCoefficients[ 2 ] * 2.0 * 0.511664 * z;
	result += shCoefficients[ 3 ] * 2.0 * 0.511664 * x;
	result += shCoefficients[ 4 ] * 2.0 * 0.429043 * x * y;
	result += shCoefficients[ 5 ] * 2.0 * 0.429043 * y * z;
	result += shCoefficients[ 6 ] * ( 0.743125 * z * z - 0.247708 );
	result += shCoefficients[ 7 ] * 2.0 * 0.429043 * x * z;
	result += shCoefficients[ 8 ] * 0.429043 * ( x * x - y * y );
	return result;
}
vec3 getLightProbeIrradiance( const in vec3 lightProbe[ 9 ], const in vec3 normal ) {
	vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
	vec3 irradiance = shGetIrradianceAt( worldNormal, lightProbe );
	return irradiance;
}
vec3 getAmbientLightIrradiance( const in vec3 ambientLightColor ) {
	vec3 irradiance = ambientLightColor;
	return irradiance;
}
float getDistanceAttenuation( const in float lightDistance, const in float cutoffDistance, const in float decayExponent ) {
	float distanceFalloff = 1.0 / max( pow( lightDistance, decayExponent ), 0.01 );
	if ( cutoffDistance > 0.0 ) {
		distanceFalloff *= pow2( saturate( 1.0 - pow4( lightDistance / cutoffDistance ) ) );
	}
	return distanceFalloff;
}
float getSpotAttenuation( const in float coneCosine, const in float penumbraCosine, const in float angleCosine ) {
	return smoothstep( coneCosine, penumbraCosine, angleCosine );
}
#if NUM_SUN_LIGHTS > 0
	struct SunLight {
		vec3 direction;
		vec3 color;
	};
	uniform SunLight sunLights[ NUM_SUN_LIGHTS ];
	void getSunLightInfo( const in SunLight sunLight, out IncidentLight light ) {
		light.color = sunLight.color;
		light.direction = sunLight.direction;
		light.visible = true;
	}
#endif
#if NUM_DIR_LIGHTS > 0
	struct DirectionalLight {
		vec3 direction;
		vec3 color;
	};
	uniform DirectionalLight directionalLights[ NUM_DIR_LIGHTS ];
	void getDirectionalLightInfo( const in DirectionalLight directionalLight, out IncidentLight light ) {
		light.color = directionalLight.color;
		light.direction = directionalLight.direction;
		light.visible = true;
	}
#endif
#if NUM_POINT_LIGHTS > 0
	struct PointLight {
		vec3 position;
		vec3 color;
		float distance;
		float decay;
	};
	uniform PointLight pointLights[ NUM_POINT_LIGHTS ];
	void getPointLightInfo( const in PointLight pointLight, const in vec3 geometryPosition, out IncidentLight light ) {
		vec3 lVector = pointLight.position - geometryPosition;
		light.direction = normalize( lVector );
		float lightDistance = length( lVector );
		light.color = pointLight.color;
		light.color *= getDistanceAttenuation( lightDistance, pointLight.distance, pointLight.decay );
		light.visible = ( light.color != vec3( 0.0 ) );
	}
#endif
#if NUM_SPOT_LIGHTS > 0
	struct SpotLight {
		vec3 position;
		vec3 direction;
		vec3 color;
		float distance;
		float decay;
		float coneCos;
		float penumbraCos;
	};
	uniform SpotLight spotLights[ NUM_SPOT_LIGHTS ];
	void getSpotLightInfo( const in SpotLight spotLight, const in vec3 geometryPosition, out IncidentLight light ) {
		vec3 lVector = spotLight.position - geometryPosition;
		light.direction = normalize( lVector );
		float angleCos = dot( light.direction, spotLight.direction );
		float spotAttenuation = getSpotAttenuation( spotLight.coneCos, spotLight.penumbraCos, angleCos );
		if ( spotAttenuation > 0.0 ) {
			float lightDistance = length( lVector );
			light.color = spotLight.color * spotAttenuation;
			light.color *= getDistanceAttenuation( lightDistance, spotLight.distance, spotLight.decay );
			light.visible = ( light.color != vec3( 0.0 ) );
		} else {
			light.color = vec3( 0.0 );
			light.visible = false;
		}
	}
#endif
#if NUM_RECT_AREA_LIGHTS > 0
	struct RectAreaLight {
		vec3 color;
		vec3 position;
		vec3 halfWidth;
		vec3 halfHeight;
	};
	uniform sampler2D ltc_1;	uniform sampler2D ltc_2;
	uniform RectAreaLight rectAreaLights[ NUM_RECT_AREA_LIGHTS ];
#endif
#if NUM_HEMI_LIGHTS > 0
	struct HemisphereLight {
		vec3 direction;
		vec3 skyColor;
		vec3 groundColor;
	};
	uniform HemisphereLight hemisphereLights[ NUM_HEMI_LIGHTS ];
	vec3 getHemisphereLightIrradiance( const in HemisphereLight hemiLight, const in vec3 normal ) {
		float dotNL = dot( normal, hemiLight.direction );
		float hemiDiffuseWeight = 0.5 * dotNL + 0.5;
		vec3 irradiance = mix( hemiLight.groundColor, hemiLight.skyColor, hemiDiffuseWeight );
		return irradiance;
	}
#endif
#include <lightprobes_pars_fragment>`,Tv=`#ifdef USE_ENVMAP
	vec3 getIBLIrradiance( const in vec3 normal ) {
		#ifdef ENVMAP_TYPE_PMREM
			vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
			vec4 envMapColor = textureLod( envMap, envMapRotation * worldNormal, ENVMAP_MAX_LOD );
			return PI * envMapColor.rgb * envMapIntensity;
		#else
			return vec3( 0.0 );
		#endif
	}
	vec3 getIBLRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
		#ifdef ENVMAP_TYPE_PMREM
			vec3 reflectVec = reflect( - viewDir, normal );
			reflectVec = normalize( mix( reflectVec, normal, pow4( roughness ) ) );
			reflectVec = transformDirectionByInverseViewMatrix( reflectVec, viewMatrix );
			vec4 envMapColor = textureLod( envMap, envMapRotation * reflectVec, roughnessToMip( roughness ) );
			return envMapColor.rgb * envMapIntensity;
		#else
			return vec3( 0.0 );
		#endif
	}
	#ifdef USE_RETROREFLECTION
		vec3 getIBLRetroRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
			#ifdef ENVMAP_TYPE_PMREM
				vec3 retroVec = normalize( mix( viewDir, normal, pow4( roughness ) ) );
				retroVec = transformDirectionByInverseViewMatrix( retroVec, viewMatrix );
				vec4 envMapColor = textureLod( envMap, envMapRotation * retroVec, roughnessToMip( roughness ) );
				return envMapColor.rgb * envMapIntensity;
			#else
				return vec3( 0.0 );
			#endif
		}
	#endif
	#ifdef USE_ANISOTROPY
		vec3 getIBLAnisotropyRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
			#ifdef ENVMAP_TYPE_PMREM
				vec3 bentNormal = cross( bitangent, viewDir );
				bentNormal = normalize( cross( bentNormal, bitangent ) );
				bentNormal = normalize( mix( bentNormal, normal, pow2( pow2( 1.0 - anisotropy * ( 1.0 - roughness ) ) ) ) );
				return getIBLRadiance( viewDir, bentNormal, roughness );
			#else
				return vec3( 0.0 );
			#endif
		}
		#ifdef USE_RETROREFLECTION
			vec3 getIBLAnisotropyRetroRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
				#ifdef ENVMAP_TYPE_PMREM
					vec3 bentNormal = cross( bitangent, viewDir );
					bentNormal = normalize( cross( bentNormal, bitangent ) );
					bentNormal = normalize( mix( bentNormal, normal, pow2( pow2( 1.0 - anisotropy * ( 1.0 - roughness ) ) ) ) );
					return getIBLRetroRadiance( viewDir, bentNormal, roughness );
				#else
					return vec3( 0.0 );
				#endif
			}
		#endif
	#endif
#endif`,Ev=`ToonMaterial material;
material.diffuseColor = diffuseColor.rgb;`,Av=`varying vec3 vViewPosition;
struct ToonMaterial {
	vec3 diffuseColor;
};
void RE_Direct_Toon( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in ToonMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 irradiance = getGradientIrradiance( geometryNormal, directLight.direction ) * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
void RE_IndirectDiffuse_Toon( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in ToonMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_Toon
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Toon`,Cv=`BlinnPhongMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.specularColor = specular;
material.specularShininess = shininess;
material.specularStrength = specularStrength;`,Rv=`varying vec3 vViewPosition;
struct BlinnPhongMaterial {
	vec3 diffuseColor;
	vec3 specularColor;
	float specularShininess;
	float specularStrength;
};
void RE_Direct_BlinnPhong( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in BlinnPhongMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
	reflectedLight.directSpecular += irradiance * BRDF_BlinnPhong( directLight.direction, geometryViewDir, geometryNormal, material.specularColor, material.specularShininess ) * material.specularStrength;
}
void RE_IndirectDiffuse_BlinnPhong( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in BlinnPhongMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_BlinnPhong
#define RE_IndirectDiffuse		RE_IndirectDiffuse_BlinnPhong`,Pv=`PhysicalMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.diffuseContribution = diffuseColor.rgb * ( 1.0 - metalnessFactor );
material.metalness = metalnessFactor;
vec3 dxy = max( abs( dFdx( nonPerturbedNormal ) ), abs( dFdy( nonPerturbedNormal ) ) );
float geometryRoughness = max( max( dxy.x, dxy.y ), dxy.z );
material.roughness = max( roughnessFactor, 0.045 );
material.roughness += geometryRoughness;
material.roughness = min( material.roughness, 1.0 );
#ifdef USE_DIFFUSE_ROUGHNESS
	float diffuseRoughnessFactor = diffuseRoughness;
	#ifdef USE_DIFFUSE_ROUGHNESSMAP
		diffuseRoughnessFactor *= texture2D( diffuseRoughnessMap, vDiffuseRoughnessMapUv ).r;
	#endif
	material.diffuseRoughness = saturate( diffuseRoughnessFactor );
#endif
#ifdef IOR
	material.ior = ior;
	#ifdef USE_SPECULAR
		float specularIntensityFactor = specularIntensity;
		vec3 specularColorFactor = specularColor;
		#ifdef USE_SPECULAR_COLORMAP
			specularColorFactor *= texture2D( specularColorMap, vSpecularColorMapUv ).rgb;
		#endif
		#ifdef USE_SPECULAR_INTENSITYMAP
			specularIntensityFactor *= texture2D( specularIntensityMap, vSpecularIntensityMapUv ).a;
		#endif
		material.specularF90 = mix( specularIntensityFactor, 1.0, metalnessFactor );
	#else
		float specularIntensityFactor = 1.0;
		vec3 specularColorFactor = vec3( 1.0 );
		material.specularF90 = 1.0;
	#endif
	material.specularColor = min( pow2( ( material.ior - 1.0 ) / ( material.ior + 1.0 ) ) * specularColorFactor, vec3( 1.0 ) ) * specularIntensityFactor;
	material.specularColorBlended = mix( material.specularColor, diffuseColor.rgb, metalnessFactor );
#else
	material.specularColor = vec3( 0.04 );
	material.specularColorBlended = mix( material.specularColor, diffuseColor.rgb, metalnessFactor );
	material.specularF90 = 1.0;
#endif
#ifdef USE_CLEARCOAT
	material.clearcoat = clearcoat;
	material.clearcoatRoughness = clearcoatRoughness;
	material.clearcoatF0 = vec3( 0.04 );
	material.clearcoatF90 = 1.0;
	#ifdef USE_CLEARCOATMAP
		material.clearcoat *= texture2D( clearcoatMap, vClearcoatMapUv ).x;
	#endif
	#ifdef USE_CLEARCOAT_ROUGHNESSMAP
		material.clearcoatRoughness *= texture2D( clearcoatRoughnessMap, vClearcoatRoughnessMapUv ).y;
	#endif
	material.clearcoat = saturate( material.clearcoat );	material.clearcoatRoughness = max( material.clearcoatRoughness, 0.045 );
	material.clearcoatRoughness += geometryRoughness;
	material.clearcoatRoughness = min( material.clearcoatRoughness, 1.0 );
#endif
#ifdef USE_DISPERSION
	material.dispersion = dispersion;
#endif
#ifdef USE_RETROREFLECTION
	material.retroreflectivity = retroreflectivity;
#endif
#ifdef USE_IRIDESCENCE
	material.iridescence = iridescence;
	material.iridescenceIOR = iridescenceIOR;
	#ifdef USE_IRIDESCENCEMAP
		material.iridescence *= texture2D( iridescenceMap, vIridescenceMapUv ).r;
	#endif
	#ifdef USE_IRIDESCENCE_THICKNESSMAP
		material.iridescenceThickness = (iridescenceThicknessMaximum - iridescenceThicknessMinimum) * texture2D( iridescenceThicknessMap, vIridescenceThicknessMapUv ).g + iridescenceThicknessMinimum;
	#else
		material.iridescenceThickness = iridescenceThicknessMaximum;
	#endif
#endif
#ifdef USE_SHEEN
	material.sheenColor = sheenColor;
	#ifdef USE_SHEEN_COLORMAP
		material.sheenColor *= texture2D( sheenColorMap, vSheenColorMapUv ).rgb;
	#endif
	material.sheenRoughness = clamp( sheenRoughness, 0.0001, 1.0 );
	#ifdef USE_SHEEN_ROUGHNESSMAP
		material.sheenRoughness *= texture2D( sheenRoughnessMap, vSheenRoughnessMapUv ).a;
	#endif
#endif
#ifdef USE_ANISOTROPY
	#ifdef USE_ANISOTROPYMAP
		mat2 anisotropyMat = mat2( anisotropyVector.x, anisotropyVector.y, - anisotropyVector.y, anisotropyVector.x );
		vec3 anisotropyPolar = texture2D( anisotropyMap, vAnisotropyMapUv ).rgb;
		vec2 anisotropyV = anisotropyMat * normalize( 2.0 * anisotropyPolar.rg - vec2( 1.0 ) ) * anisotropyPolar.b;
	#else
		vec2 anisotropyV = anisotropyVector;
	#endif
	material.anisotropy = length( anisotropyV );
	if( material.anisotropy == 0.0 ) {
		anisotropyV = vec2( 1.0, 0.0 );
	} else {
		anisotropyV /= material.anisotropy;
		material.anisotropy = saturate( material.anisotropy );
	}
	material.alphaT = mix( pow2( material.roughness ), 1.0, pow2( material.anisotropy ) );
	material.anisotropyT = tbn[ 0 ] * anisotropyV.x + tbn[ 1 ] * anisotropyV.y;
	material.anisotropyB = tbn[ 1 ] * anisotropyV.x - tbn[ 0 ] * anisotropyV.y;
#endif`,Iv=`uniform sampler2D dfgLUT;
struct PhysicalMaterial {
	vec3 diffuseColor;
	vec3 diffuseContribution;
	vec3 specularColor;
	vec3 specularColorBlended;
	float roughness;
	float metalness;
	float specularF90;
	float dispersion;
	vec2 dfg;
	vec3 multiScatteringCompensation;
	#ifdef USE_DIFFUSE_ROUGHNESS
		float diffuseRoughness;
	#endif
	#ifdef USE_RETROREFLECTION
		float retroreflectivity;
	#endif
	#ifdef USE_CLEARCOAT
		float clearcoat;
		float clearcoatRoughness;
		vec3 clearcoatF0;
		float clearcoatF90;
	#endif
	#ifdef USE_IRIDESCENCE
		float iridescence;
		float iridescenceIOR;
		float iridescenceThickness;
		vec3 iridescenceFresnel;
		vec3 iridescenceF0Dielectric;
		vec3 iridescenceF0Metallic;
	#endif
	#ifdef USE_SHEEN
		vec3 sheenColor;
		float sheenRoughness;
	#endif
	#ifdef IOR
		float ior;
	#endif
	#ifdef USE_TRANSMISSION
		float transmission;
		float transmissionAlpha;
		float thickness;
		float attenuationDistance;
		vec3 attenuationColor;
	#endif
	#ifdef USE_ANISOTROPY
		float anisotropy;
		float alphaT;
		vec3 anisotropyT;
		vec3 anisotropyB;
	#endif
};
vec3 clearcoatSpecularDirect = vec3( 0.0 );
vec3 clearcoatSpecularIndirect = vec3( 0.0 );
vec3 sheenSpecularDirect = vec3( 0.0 );
vec3 sheenSpecularIndirect = vec3(0.0 );
vec3 Schlick_to_F0( const in vec3 f, const in float f90, const in float dotVH ) {
    float x = clamp( 1.0 - dotVH, 0.0, 1.0 );
    float x2 = x * x;
    float x5 = clamp( x * x2 * x2, 0.0, 0.9999 );
    return ( f - vec3( f90 ) * x5 ) / ( 1.0 - x5 );
}
#ifdef USE_DIFFUSE_ROUGHNESS
	const float EON_EPSILON = 1e-7;
	float FON_DirectionalAlbedo( const in float mu, const in float roughness, const in float A ) {
		float muComp = 1.0 - mu;
		float gOverPi = muComp * ( 0.0571085289 + muComp * ( 0.491881867 + muComp * ( - 0.332181442 + muComp * 0.0714429953 ) ) );
		return A * ( 1.0 + roughness * gOverPi );
	}
	vec3 BRDF_EON( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in vec3 diffuseColor, const in float roughness ) {
		vec3 rho = saturate( diffuseColor );
		if ( roughness <= EON_EPSILON ) return BRDF_Lambert( rho );
		float dotNL = saturate( dot( normal, lightDir ) );
		float dotNV = saturate( dot( normal, viewDir ) );
		float s = dot( lightDir, viewDir ) - dotNL * dotNV;
		float sOverT = ( s > 0.0 ) ? s / max( max( dotNL, dotNV ), EON_EPSILON ) : s;
		float A = 1.0 / ( 1.0 + ( 0.5 - 2.0 / ( 3.0 * PI ) ) * roughness );
		vec3 singleScatter = rho * RECIPROCAL_PI * A * ( 1.0 + roughness * sOverT );
		float averageAlbedo = A * ( 1.0 + ( 2.0 / 3.0 - 28.0 / ( 15.0 * PI ) ) * roughness );
		float albedoV = FON_DirectionalAlbedo( dotNV, roughness, A );
		float albedoL = FON_DirectionalAlbedo( dotNL, roughness, A );
		vec3 rhoMultiScatter = rho * rho * averageAlbedo / max( vec3( EON_EPSILON ), vec3( 1.0 ) - rho * ( 1.0 - averageAlbedo ) );
		vec3 multiScatter = rhoMultiScatter * RECIPROCAL_PI
			* max( EON_EPSILON, 1.0 - albedoV )
			* max( EON_EPSILON, 1.0 - albedoL )
			/ max( EON_EPSILON, 1.0 - averageAlbedo );
		return singleScatter + multiScatter;
	}
	vec3 EON_DirectionalAlbedo( const in vec3 diffuseColor, const in float roughness, const in float dotNV ) {
		vec3 rho = saturate( diffuseColor );
		if ( roughness <= EON_EPSILON ) return rho;
		float A = 1.0 / ( 1.0 + ( 0.5 - 2.0 / ( 3.0 * PI ) ) * roughness );
		float directionalAlbedo = FON_DirectionalAlbedo( dotNV, roughness, A );
		float averageAlbedo = A * ( 1.0 + ( 2.0 / 3.0 - 28.0 / ( 15.0 * PI ) ) * roughness );
		vec3 rhoMultiScatter = rho * rho * averageAlbedo / max( vec3( EON_EPSILON ), vec3( 1.0 ) - rho * ( 1.0 - averageAlbedo ) );
		return rho * directionalAlbedo + rhoMultiScatter * ( 1.0 - directionalAlbedo );
	}
#endif
float V_GGX_SmithCorrelated( const in float alpha, const in float dotNL, const in float dotNV ) {
	float a2 = pow2( alpha );
	float gv = dotNL * sqrt( a2 + ( 1.0 - a2 ) * pow2( dotNV ) );
	float gl = dotNV * sqrt( a2 + ( 1.0 - a2 ) * pow2( dotNL ) );
	return 0.5 / max( gv + gl, EPSILON );
}
float D_GGX( const in float alpha, const in float dotNH ) {
	float a2 = pow2( alpha );
	float denom = pow2( dotNH ) * ( a2 - 1.0 ) + 1.0;
	return RECIPROCAL_PI * a2 / pow2( denom );
}
#ifdef USE_ANISOTROPY
	float V_GGX_SmithCorrelated_Anisotropic( const in float alphaT, const in float alphaB, const in float dotTV, const in float dotBV, const in float dotTL, const in float dotBL, const in float dotNV, const in float dotNL ) {
		float gv = dotNL * length( vec3( alphaT * dotTV, alphaB * dotBV, dotNV ) );
		float gl = dotNV * length( vec3( alphaT * dotTL, alphaB * dotBL, dotNL ) );
		return 0.5 / max( gv + gl, EPSILON );
	}
	float D_GGX_Anisotropic( const in float alphaT, const in float alphaB, const in float dotNH, const in float dotTH, const in float dotBH ) {
		float a2 = alphaT * alphaB;
		highp vec3 v = vec3( alphaB * dotTH, alphaT * dotBH, a2 * dotNH );
		highp float v2 = dot( v, v );
		float w2 = a2 / v2;
		return RECIPROCAL_PI * a2 * pow2 ( w2 );
	}
#endif
#ifdef USE_CLEARCOAT
	vec3 BRDF_GGX_Clearcoat( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in PhysicalMaterial material) {
		vec3 f0 = material.clearcoatF0;
		float f90 = material.clearcoatF90;
		float roughness = max( material.clearcoatRoughness, 0.045 );
		float alpha = pow2( roughness );
		vec3 halfDir = normalize( lightDir + viewDir );
		float dotNL = saturate( dot( normal, lightDir ) );
		float dotNV = saturate( dot( normal, viewDir ) );
		float dotNH = saturate( dot( normal, halfDir ) );
		float dotVH = saturate( dot( viewDir, halfDir ) );
		vec3 F = F_Schlick( f0, f90, dotVH );
		float V = V_GGX_SmithCorrelated( alpha, dotNL, dotNV );
		float D = D_GGX( alpha, dotNH );
		return F * ( V * D );
	}
#endif
vec3 BRDF_GGX( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in PhysicalMaterial material ) {
	vec3 f0 = material.specularColorBlended;
	float f90 = material.specularF90;
	float roughness = max( material.roughness, 0.045 );
	float alpha = pow2( roughness );
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNL = saturate( dot( normal, lightDir ) );
	float dotNV = saturate( dot( normal, viewDir ) );
	float dotNH = saturate( dot( normal, halfDir ) );
	float dotVH = saturate( dot( viewDir, halfDir ) );
	vec3 F = F_Schlick( f0, f90, dotVH );
	#ifdef USE_IRIDESCENCE
		F = mix( F, material.iridescenceFresnel, material.iridescence );
	#endif
	#ifdef USE_ANISOTROPY
		float dotTL = dot( material.anisotropyT, lightDir );
		float dotTV = dot( material.anisotropyT, viewDir );
		float dotTH = dot( material.anisotropyT, halfDir );
		float dotBL = dot( material.anisotropyB, lightDir );
		float dotBV = dot( material.anisotropyB, viewDir );
		float dotBH = dot( material.anisotropyB, halfDir );
		float alphaT = max( material.alphaT, alpha );
		float V = V_GGX_SmithCorrelated_Anisotropic( alphaT, alpha, dotTV, dotBV, dotTL, dotBL, dotNV, dotNL );
		float D = D_GGX_Anisotropic( alphaT, alpha, dotNH, dotTH, dotBH );
	#else
		float V = V_GGX_SmithCorrelated( alpha, dotNL, dotNV );
		float D = D_GGX( alpha, dotNH );
	#endif
	return F * ( V * D );
}
vec2 LTC_Uv( const in vec3 N, const in vec3 V, const in float roughness ) {
	const float LUT_SIZE = 64.0;
	const float LUT_SCALE = ( LUT_SIZE - 1.0 ) / LUT_SIZE;
	const float LUT_BIAS = 0.5 / LUT_SIZE;
	float dotNV = saturate( dot( N, V ) );
	vec2 uv = vec2( roughness, sqrt( 1.0 - dotNV ) );
	uv = uv * LUT_SCALE + LUT_BIAS;
	return uv;
}
float LTC_ClippedSphereFormFactor( const in vec3 f ) {
	float l = length( f );
	return max( ( l * l + f.z ) / ( l + 1.0 ), 0.0 );
}
vec3 LTC_EdgeVectorFormFactor( const in vec3 v1, const in vec3 v2 ) {
	float x = dot( v1, v2 );
	float y = abs( x );
	float a = 0.8543985 + ( 0.4965155 + 0.0145206 * y ) * y;
	float b = 3.4175940 + ( 4.1616724 + y ) * y;
	float v = a / b;
	float theta_sintheta = ( x > 0.0 ) ? v : 0.5 * inversesqrt( max( 1.0 - x * x, 1e-7 ) ) - v;
	return cross( v1, v2 ) * theta_sintheta;
}
vec3 LTC_Evaluate( const in vec3 N, const in vec3 V, const in vec3 P, const in mat3 mInv, const in vec3 rectCoords[ 4 ] ) {
	vec3 v1 = rectCoords[ 1 ] - rectCoords[ 0 ];
	vec3 v2 = rectCoords[ 3 ] - rectCoords[ 0 ];
	vec3 lightNormal = cross( v1, v2 );
	if( dot( lightNormal, P - rectCoords[ 0 ] ) < 0.0 ) return vec3( 0.0 );
	vec3 T1, T2;
	T1 = normalize( V - N * dot( V, N ) );
	T2 = - cross( N, T1 );
	mat3 mat = mInv * transpose( mat3( T1, T2, N ) );
	vec3 coords[ 4 ];
	coords[ 0 ] = mat * ( rectCoords[ 0 ] - P );
	coords[ 1 ] = mat * ( rectCoords[ 1 ] - P );
	coords[ 2 ] = mat * ( rectCoords[ 2 ] - P );
	coords[ 3 ] = mat * ( rectCoords[ 3 ] - P );
	coords[ 0 ] = normalize( coords[ 0 ] );
	coords[ 1 ] = normalize( coords[ 1 ] );
	coords[ 2 ] = normalize( coords[ 2 ] );
	coords[ 3 ] = normalize( coords[ 3 ] );
	vec3 vectorFormFactor = vec3( 0.0 );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 0 ], coords[ 1 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 1 ], coords[ 2 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 2 ], coords[ 3 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 3 ], coords[ 0 ] );
	float result = LTC_ClippedSphereFormFactor( vectorFormFactor );
	return vec3( result );
}
#if defined( USE_SHEEN )
float D_Charlie( float roughness, float dotNH ) {
	float alpha = pow2( roughness );
	float invAlpha = 1.0 / alpha;
	float cos2h = dotNH * dotNH;
	float sin2h = max( 1.0 - cos2h, 0.0078125 );
	return ( 2.0 + invAlpha ) * pow( sin2h, invAlpha * 0.5 ) / ( 2.0 * PI );
}
float V_Neubelt( float dotNV, float dotNL ) {
	return saturate( 1.0 / ( 4.0 * ( dotNL + dotNV - dotNL * dotNV ) ) );
}
vec3 BRDF_Sheen( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, vec3 sheenColor, const in float sheenRoughness ) {
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNL = saturate( dot( normal, lightDir ) );
	float dotNV = saturate( dot( normal, viewDir ) );
	float dotNH = saturate( dot( normal, halfDir ) );
	float D = D_Charlie( sheenRoughness, dotNH );
	float V = V_Neubelt( dotNV, dotNL );
	return sheenColor * ( D * V );
}
#endif
float IBLSheenBRDF( const in vec3 normal, const in vec3 viewDir, const in float roughness ) {
	float dotNV = saturate( dot( normal, viewDir ) );
	float r2 = roughness * roughness;
	float rInv = 1.0 / ( roughness + 0.1 );
	float a = -1.9362 + 1.0678 * roughness + 0.4573 * r2 - 0.8469 * rInv;
	float b = -0.6014 + 0.5538 * roughness - 0.4670 * r2 - 0.1255 * rInv;
	float DG = exp( a * dotNV + b );
	return saturate( DG );
}
vec3 EnvironmentBRDF( const in vec3 normal, const in vec3 viewDir, const in vec3 specularColor, const in float specularF90, const in float roughness ) {
	float dotNV = saturate( dot( normal, viewDir ) );
	vec2 fab = texture2D( dfgLUT, vec2( roughness, dotNV ) ).rg;
	return specularColor * fab.x + specularF90 * fab.y;
}
#ifdef USE_IRIDESCENCE
void computeMultiscatteringIridescence( const in vec2 fab, const in vec3 specularColor, const in float specularF90, const in float iridescence, const in vec3 iridescenceF0, inout vec3 singleScatter, inout vec3 multiScatter ) {
#else
void computeMultiscattering( const in vec2 fab, const in vec3 specularColor, const in float specularF90, inout vec3 singleScatter, inout vec3 multiScatter ) {
#endif
	#ifdef USE_IRIDESCENCE
		vec3 Fr = mix( specularColor, iridescenceF0, iridescence );
	#else
		vec3 Fr = specularColor;
	#endif
	vec3 FssEss = Fr * fab.x + specularF90 * fab.y;
	float Ess = fab.x + fab.y;
	float Ems = 1.0 - Ess;
	vec3 Favg = Fr + ( 1.0 - Fr ) * 0.047619;	vec3 Fms = FssEss * Favg / ( 1.0 - Ems * Favg );
	singleScatter += FssEss;
	multiScatter += Fms * Ems;
}
#if NUM_RECT_AREA_LIGHTS > 0
	void RE_Direct_RectArea_Physical( const in RectAreaLight rectAreaLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
		vec3 normal = geometryNormal;
		vec3 viewDir = geometryViewDir;
		vec3 position = geometryPosition;
		vec3 lightPos = rectAreaLight.position;
		vec3 halfWidth = rectAreaLight.halfWidth;
		vec3 halfHeight = rectAreaLight.halfHeight;
		vec3 lightColor = rectAreaLight.color;
		float roughness = material.roughness;
		vec3 rectCoords[ 4 ];
		rectCoords[ 0 ] = lightPos + halfWidth - halfHeight;		rectCoords[ 1 ] = lightPos - halfWidth - halfHeight;
		rectCoords[ 2 ] = lightPos - halfWidth + halfHeight;
		rectCoords[ 3 ] = lightPos + halfWidth + halfHeight;
		vec2 uv = LTC_Uv( normal, viewDir, roughness );
		vec4 t1 = texture2D( ltc_1, uv );
		vec4 t2 = texture2D( ltc_2, uv );
		mat3 mInv = mat3(
			vec3( t1.x, 0, t1.y ),
			vec3(    0, 1,    0 ),
			vec3( t1.z, 0, t1.w )
		);
		vec3 fresnel = ( material.specularColorBlended * t2.x + ( material.specularF90 - material.specularColorBlended ) * t2.y );
		reflectedLight.directSpecular += lightColor * fresnel * LTC_Evaluate( normal, viewDir, position, mInv, rectCoords );
		reflectedLight.directDiffuse += lightColor * material.diffuseContribution * LTC_Evaluate( normal, viewDir, position, mat3( 1.0 ), rectCoords );
		#ifdef USE_CLEARCOAT
			vec3 Ncc = geometryClearcoatNormal;
			vec2 uvClearcoat = LTC_Uv( Ncc, viewDir, material.clearcoatRoughness );
			vec4 t1Clearcoat = texture2D( ltc_1, uvClearcoat );
			vec4 t2Clearcoat = texture2D( ltc_2, uvClearcoat );
			mat3 mInvClearcoat = mat3(
				vec3( t1Clearcoat.x, 0, t1Clearcoat.y ),
				vec3(             0, 1,             0 ),
				vec3( t1Clearcoat.z, 0, t1Clearcoat.w )
			);
			vec3 fresnelClearcoat = material.clearcoatF0 * t2Clearcoat.x + ( material.clearcoatF90 - material.clearcoatF0 ) * t2Clearcoat.y;
			clearcoatSpecularDirect += lightColor * fresnelClearcoat * LTC_Evaluate( Ncc, viewDir, position, mInvClearcoat, rectCoords );
		#endif
	}
#endif
void RE_Direct_Physical( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	#ifdef USE_CLEARCOAT
		float dotNLcc = saturate( dot( geometryClearcoatNormal, directLight.direction ) );
		vec3 ccIrradiance = dotNLcc * directLight.color;
		clearcoatSpecularDirect += ccIrradiance * BRDF_GGX_Clearcoat( directLight.direction, geometryViewDir, geometryClearcoatNormal, material );
	#endif
	#ifdef USE_SHEEN
 
 		sheenSpecularDirect += irradiance * BRDF_Sheen( directLight.direction, geometryViewDir, geometryNormal, material.sheenColor, material.sheenRoughness );
 
 		float sheenAlbedoV = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
 		float sheenAlbedoL = IBLSheenBRDF( geometryNormal, directLight.direction, material.sheenRoughness );
 
 		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * max( sheenAlbedoV, sheenAlbedoL );
 
 		irradiance *= sheenEnergyComp;
 
 	#endif
	vec3 specularBRDF = BRDF_GGX( directLight.direction, geometryViewDir, geometryNormal, material );
	#ifdef USE_RETROREFLECTION
		vec3 retroViewDir = reflect( - geometryViewDir, geometryNormal );
		vec3 retroSpecularBRDF = BRDF_GGX( directLight.direction, retroViewDir, geometryNormal, material );
		specularBRDF = mix( specularBRDF, retroSpecularBRDF, saturate( material.retroreflectivity ) );
	#endif
	reflectedLight.directSpecular += irradiance * specularBRDF * material.multiScatteringCompensation;
	vec3 halfDir = normalize( directLight.direction + geometryViewDir );
	float dotVH = saturate( dot( geometryViewDir, halfDir ) );
	vec3 F = F_Schlick( material.specularColor, material.specularF90, dotVH );
	#ifdef USE_RETROREFLECTION
		vec3 retroHalfDir = normalize( directLight.direction + retroViewDir );
		float dotRetroVH = saturate( dot( retroViewDir, retroHalfDir ) );
		vec3 retroF = F_Schlick( material.specularColor, material.specularF90, dotRetroVH );
		F = mix( F, retroF, saturate( material.retroreflectivity ) );
	#endif
	#ifdef USE_DIFFUSE_ROUGHNESS
		vec3 diffuseBRDF = BRDF_EON( directLight.direction, geometryViewDir, geometryNormal, material.diffuseColor, material.diffuseRoughness ) * ( 1.0 - material.metalness );
	#else
		vec3 diffuseBRDF = BRDF_Lambert( material.diffuseContribution );
	#endif
	reflectedLight.directDiffuse += irradiance * diffuseBRDF * ( 1.0 - F );
}
void RE_IndirectDiffuse_Physical( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 singleScattering = vec3( 0.0 );
	vec3 multiScattering = vec3( 0.0 );
	#ifdef USE_IRIDESCENCE
		computeMultiscatteringIridescence( material.dfg, material.specularColor, material.specularF90, material.iridescence, material.iridescenceF0Dielectric, singleScattering, multiScattering );
	#else
		computeMultiscattering( material.dfg, material.specularColor, material.specularF90, singleScattering, multiScattering );
	#endif
	#ifdef USE_DIFFUSE_ROUGHNESS
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		vec3 diffuseAlbedo = EON_DirectionalAlbedo( material.diffuseColor, material.diffuseRoughness, dotNV ) * ( 1.0 - material.metalness );
		vec3 diffuse = irradiance * RECIPROCAL_PI * diffuseAlbedo * ( 1.0 - singleScattering - multiScattering );
	#else
		vec3 diffuse = irradiance * BRDF_Lambert( material.diffuseContribution ) * ( 1.0 - singleScattering - multiScattering );
	#endif
	#ifdef USE_SHEEN
		float sheenAlbedo = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
		sheenSpecularIndirect += irradiance * material.sheenColor * sheenAlbedo * RECIPROCAL_PI;
		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * sheenAlbedo;
		diffuse *= sheenEnergyComp;
	#endif
	reflectedLight.indirectDiffuse += diffuse;
}
void RE_IndirectSpecular_Physical( const in vec3 radiance, const in vec3 irradiance, const in vec3 clearcoatRadiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight) {
	#ifdef USE_CLEARCOAT
		clearcoatSpecularIndirect += clearcoatRadiance * EnvironmentBRDF( geometryClearcoatNormal, geometryViewDir, material.clearcoatF0, material.clearcoatF90, material.clearcoatRoughness );
	#endif
	#ifdef USE_SHEEN
		sheenSpecularIndirect += irradiance * material.sheenColor * IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness ) * RECIPROCAL_PI;
 	#endif
	vec3 singleScatteringDielectric = vec3( 0.0 );
	vec3 multiScatteringDielectric = vec3( 0.0 );
	vec3 singleScatteringMetallic = vec3( 0.0 );
	vec3 multiScatteringMetallic = vec3( 0.0 );
	#ifdef USE_IRIDESCENCE
		computeMultiscatteringIridescence( material.dfg, material.specularColor, material.specularF90, material.iridescence, material.iridescenceF0Dielectric, singleScatteringDielectric, multiScatteringDielectric );
		computeMultiscatteringIridescence( material.dfg, material.diffuseColor, material.specularF90, material.iridescence, material.iridescenceF0Metallic, singleScatteringMetallic, multiScatteringMetallic );
	#else
		computeMultiscattering( material.dfg, material.specularColor, material.specularF90, singleScatteringDielectric, multiScatteringDielectric );
		computeMultiscattering( material.dfg, material.diffuseColor, material.specularF90, singleScatteringMetallic, multiScatteringMetallic );
	#endif
	vec3 singleScattering = mix( singleScatteringDielectric, singleScatteringMetallic, material.metalness );
	vec3 multiScattering = mix( multiScatteringDielectric, multiScatteringMetallic, material.metalness );
	vec3 totalScatteringDielectric = singleScatteringDielectric + multiScatteringDielectric;
	#ifdef USE_DIFFUSE_ROUGHNESS
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		vec3 diffuse = EON_DirectionalAlbedo( material.diffuseColor, material.diffuseRoughness, dotNV ) * ( 1.0 - material.metalness ) * ( 1.0 - totalScatteringDielectric );
	#else
		vec3 diffuse = material.diffuseContribution * ( 1.0 - totalScatteringDielectric );
	#endif
	vec3 cosineWeightedIrradiance = irradiance * RECIPROCAL_PI;
	vec3 indirectSpecular = radiance * singleScattering;
	indirectSpecular += multiScattering * cosineWeightedIrradiance;
	vec3 indirectDiffuse = diffuse * cosineWeightedIrradiance;
	#ifdef USE_SHEEN
		float sheenAlbedo = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * sheenAlbedo;
		indirectSpecular *= sheenEnergyComp;
		indirectDiffuse *= sheenEnergyComp;
	#endif
	reflectedLight.indirectSpecular += indirectSpecular;
	reflectedLight.indirectDiffuse += indirectDiffuse;
}
#define RE_Direct				RE_Direct_Physical
#define RE_Direct_RectArea		RE_Direct_RectArea_Physical
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Physical
#define RE_IndirectSpecular		RE_IndirectSpecular_Physical
float computeSpecularOcclusion( const in float dotNV, const in float ambientOcclusion, const in float roughness ) {
	return saturate( pow( dotNV + ambientOcclusion, exp2( - 16.0 * roughness - 1.0 ) ) - 1.0 + ambientOcclusion );
}`,Dv=`
vec3 geometryPosition = - vViewPosition;
vec3 geometryNormal = normal;
vec3 geometryViewDir = ( isOrthographic ) ? vec3( 0, 0, 1 ) : normalize( vViewPosition );
vec3 geometryClearcoatNormal = vec3( 0.0 );
#ifdef USE_CLEARCOAT
	geometryClearcoatNormal = clearcoatNormal;
#endif
#ifdef USE_IRIDESCENCE
	float dotNVi = saturate( dot( normal, geometryViewDir ) );
	if ( material.iridescenceThickness == 0.0 ) {
		material.iridescence = 0.0;
	} else {
		material.iridescence = saturate( material.iridescence );
	}
	if ( material.iridescence > 0.0 ) {
		vec3 iridescenceFresnelDielectric = evalIridescence( 1.0, material.iridescenceIOR, dotNVi, material.iridescenceThickness, material.specularColor );
		vec3 iridescenceFresnelMetallic = evalIridescence( 1.0, material.iridescenceIOR, dotNVi, material.iridescenceThickness, material.diffuseColor );
		material.iridescenceFresnel = mix( iridescenceFresnelDielectric, iridescenceFresnelMetallic, material.metalness );
		material.iridescenceF0Dielectric = Schlick_to_F0( iridescenceFresnelDielectric, 1.0, dotNVi );
		material.iridescenceF0Metallic = Schlick_to_F0( iridescenceFresnelMetallic, 1.0, dotNVi );
	}
#endif
#ifdef STANDARD
	float dotNVms = saturate( dot( geometryNormal, geometryViewDir ) );
	material.dfg = texture2D( dfgLUT, vec2( material.roughness, dotNVms ) ).rg;
	#if ( NUM_SUN_LIGHTS > 0 || NUM_DIR_LIGHTS > 0 || NUM_POINT_LIGHTS > 0 || NUM_SPOT_LIGHTS > 0 )
		float EssMs = material.dfg.x + material.dfg.y;
		material.multiScatteringCompensation = 1.0 + material.specularColorBlended * ( 1.0 / EssMs - 1.0 );
	#endif
#endif
IncidentLight directLight;
#if ( NUM_POINT_LIGHTS > 0 ) && defined( RE_Direct )
	PointLight pointLight;
	#if defined( USE_SHADOWMAP ) && NUM_POINT_LIGHT_SHADOWS > 0
	PointLightShadow pointLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_POINT_LIGHTS; i ++ ) {
		pointLight = pointLights[ i ];
		getPointLightInfo( pointLight, geometryPosition, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_POINT_LIGHT_SHADOWS ) && ( defined( SHADOWMAP_TYPE_PCF ) || defined( SHADOWMAP_TYPE_BASIC ) )
		pointLightShadow = pointLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getPointShadow( pointShadowMap[ i ], pointLightShadow.shadowMapSize, pointLightShadow.shadowIntensity, pointLightShadow.shadowBias, pointLightShadow.shadowRadius, vPointShadowCoord[ i ], pointLightShadow.shadowCameraNear, pointLightShadow.shadowCameraFar ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_SPOT_LIGHTS > 0 ) && defined( RE_Direct )
	SpotLight spotLight;
	vec4 spotColor;
	vec3 spotLightCoord;
	bool inSpotLightMap;
	#if defined( USE_SHADOWMAP ) && NUM_SPOT_LIGHT_SHADOWS > 0
	SpotLightShadow spotLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHTS; i ++ ) {
		spotLight = spotLights[ i ];
		getSpotLightInfo( spotLight, geometryPosition, directLight );
		#if ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS )
		#define SPOT_LIGHT_MAP_INDEX UNROLLED_LOOP_INDEX
		#elif ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
		#define SPOT_LIGHT_MAP_INDEX NUM_SPOT_LIGHT_MAPS
		#else
		#define SPOT_LIGHT_MAP_INDEX ( UNROLLED_LOOP_INDEX - NUM_SPOT_LIGHT_SHADOWS + NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS )
		#endif
		#if ( SPOT_LIGHT_MAP_INDEX < NUM_SPOT_LIGHT_MAPS )
			spotLightCoord = vSpotLightCoord[ i ].xyz / vSpotLightCoord[ i ].w;
			inSpotLightMap = all( lessThan( abs( spotLightCoord * 2. - 1. ), vec3( 1.0 ) ) );
			spotColor = texture2D( spotLightMap[ SPOT_LIGHT_MAP_INDEX ], spotLightCoord.xy );
			directLight.color = inSpotLightMap ? directLight.color * spotColor.rgb : directLight.color;
		#endif
		#undef SPOT_LIGHT_MAP_INDEX
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
		spotLightShadow = spotLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( spotShadowMap[ i ], spotLightShadow.shadowMapSize, spotLightShadow.shadowIntensity, spotLightShadow.shadowBias, spotLightShadow.shadowRadius, vSpotLightCoord[ i ] ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_SUN_LIGHTS > 0 ) && defined( RE_Direct )
	SunLight sunLight;
	#if defined( USE_SHADOWMAP ) && NUM_SUN_LIGHT_SHADOWS > 0
	SunLightShadow sunLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SUN_LIGHTS; i ++ ) {
		sunLight = sunLights[ i ];
		getSunLightInfo( sunLight, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_SUN_LIGHT_SHADOWS )
		sunLightShadow = sunLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getSunShadow( sunShadowMap[ i ], sunLightShadow, UNROLLED_LOOP_INDEX ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_DIR_LIGHTS > 0 ) && defined( RE_Direct )
	DirectionalLight directionalLight;
	#if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
	DirectionalLightShadow directionalLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHTS; i ++ ) {
		directionalLight = directionalLights[ i ];
		getDirectionalLightInfo( directionalLight, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_DIR_LIGHT_SHADOWS )
		directionalLightShadow = directionalLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( directionalShadowMap[ i ], directionalLightShadow.shadowMapSize, directionalLightShadow.shadowIntensity, directionalLightShadow.shadowBias, directionalLightShadow.shadowRadius, vDirectionalShadowCoord[ i ] ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_RECT_AREA_LIGHTS > 0 ) && defined( RE_Direct_RectArea )
	RectAreaLight rectAreaLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_RECT_AREA_LIGHTS; i ++ ) {
		rectAreaLight = rectAreaLights[ i ];
		RE_Direct_RectArea( rectAreaLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if defined( RE_IndirectDiffuse )
	vec3 iblIrradiance = vec3( 0.0 );
	vec3 irradiance = getAmbientLightIrradiance( ambientLightColor );
	#if defined( USE_LIGHT_PROBES )
		irradiance += getLightProbeIrradiance( lightProbe, geometryNormal );
	#endif
	#if ( NUM_HEMI_LIGHTS > 0 )
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_HEMI_LIGHTS; i ++ ) {
			irradiance += getHemisphereLightIrradiance( hemisphereLights[ i ], geometryNormal );
		}
		#pragma unroll_loop_end
	#endif
	#if NUM_LIGHT_PROBE_GRIDS > 0
		vec3 probeWorldPos = ( ( vec4( geometryPosition, 1.0 ) - viewMatrix[ 3 ] ) * viewMatrix ).xyz;
		vec3 probeWorldNormal = transformNormalByInverseViewMatrix( geometryNormal, viewMatrix );
		int probeGrid = - 1;
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_LIGHT_PROBE_GRIDS; i ++ ) {
			if ( isInsideLightProbeGrid( probeWorldPos, probeWorldNormal, probesMin[ i ], probesMax[ i ], probesResolution[ i ] ) ) probeGrid = UNROLLED_LOOP_INDEX;
		}
		#pragma unroll_loop_end
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_LIGHT_PROBE_GRIDS; i ++ ) {
			if ( probeGrid == UNROLLED_LOOP_INDEX ) irradiance += getLightProbeGridIrradiance( probesSH[ i ], probesMin[ i ], probesMax[ i ], probesResolution[ i ], probeWorldPos, probeWorldNormal );
		}
		#pragma unroll_loop_end
	#endif
#endif
#if defined( RE_IndirectSpecular )
	vec3 radiance = vec3( 0.0 );
	vec3 clearcoatRadiance = vec3( 0.0 );
#endif`,Lv=`#if defined( RE_IndirectDiffuse )
	#ifdef USE_LIGHTMAP
		vec4 lightMapTexel = texture2D( lightMap, vLightMapUv );
		vec3 lightMapIrradiance = lightMapTexel.rgb * lightMapIntensity;
		irradiance += lightMapIrradiance;
	#endif
	#if defined( USE_ENVMAP ) && defined( ENVMAP_TYPE_PMREM )
		#if defined( STANDARD ) || defined( LAMBERT ) || defined( PHONG )
			iblIrradiance += getIBLIrradiance( geometryNormal );
		#endif
	#endif
#endif
#if defined( USE_ENVMAP ) && defined( RE_IndirectSpecular )
	#ifdef USE_ANISOTROPY
		vec3 iblRadiance = getIBLAnisotropyRadiance( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
	#else
		vec3 iblRadiance = getIBLRadiance( geometryViewDir, geometryNormal, material.roughness );
	#endif
	#ifdef USE_RETROREFLECTION
		#ifdef USE_ANISOTROPY
			vec3 retroIBLRadiance = getIBLAnisotropyRetroRadiance( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
		#else
			vec3 retroIBLRadiance = getIBLRetroRadiance( geometryViewDir, geometryNormal, material.roughness );
		#endif
		iblRadiance = mix( iblRadiance, retroIBLRadiance, saturate( material.retroreflectivity ) );
	#endif
	radiance += iblRadiance;
	#ifdef USE_CLEARCOAT
		clearcoatRadiance += getIBLRadiance( geometryViewDir, geometryClearcoatNormal, material.clearcoatRoughness );
	#endif
#endif`,Uv=`#if defined( RE_IndirectDiffuse )
	#if defined( LAMBERT ) || defined( PHONG )
		irradiance += iblIrradiance;
	#endif
	RE_IndirectDiffuse( irradiance, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
#endif
#if defined( RE_IndirectSpecular )
	RE_IndirectSpecular( radiance, iblIrradiance, clearcoatRadiance, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
#endif`,Nv=`#if NUM_LIGHT_PROBE_GRIDS > 0
uniform highp sampler3D probesSH[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesMin[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesMax[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesResolution[ NUM_LIGHT_PROBE_GRIDS ];
bool isInsideLightProbeGrid( vec3 worldPos, vec3 worldNormal, vec3 probesMin, vec3 probesMax, vec3 probesResolution ) {
	vec3 spacing = ( probesMax - probesMin ) / probesResolution;
	vec3 samplePos = worldPos + worldNormal * spacing * 0.5;
	vec3 margin = spacing * 0.01;
	return all( greaterThanEqual( samplePos, probesMin - margin ) ) && all( lessThanEqual( samplePos, probesMax + margin ) );
}
vec3 getLightProbeGridIrradiance( highp sampler3D probesSH, vec3 probesMin, vec3 probesMax, vec3 probesResolution, vec3 worldPos, vec3 worldNormal ) {
	vec3 res = probesResolution;
	vec3 gridRange = probesMax - probesMin;
	vec3 probeSpacing = gridRange / res;
	vec3 samplePos = worldPos + worldNormal * probeSpacing * 0.5;
	vec3 uvw = clamp( ( samplePos - probesMin ) / gridRange, 0.5 / res, 1.0 - 0.5 / res );
	float nz          = res.z;
	float paddedSlices = nz + 2.0;
	float atlasDepth  = 7.0 * paddedSlices;
	float uvZBase     = uvw.z * nz + 1.0;
	vec4 s0 = texture( probesSH, vec3( uvw.xy, ( uvZBase                       ) / atlasDepth ) );
	vec4 s1 = texture( probesSH, vec3( uvw.xy, ( uvZBase +       paddedSlices   ) / atlasDepth ) );
	vec4 s2 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 2.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s3 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 3.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s4 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 4.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s5 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 5.0 * paddedSlices   ) / atlasDepth ) );
	vec4 s6 = texture( probesSH, vec3( uvw.xy, ( uvZBase + 6.0 * paddedSlices   ) / atlasDepth ) );
	vec3 c0 = s0.xyz;
	vec3 c1 = vec3( s0.w, s1.xy );
	vec3 c2 = vec3( s1.zw, s2.x );
	vec3 c3 = s2.yzw;
	vec3 c4 = s3.xyz;
	vec3 c5 = vec3( s3.w, s4.xy );
	vec3 c6 = vec3( s4.zw, s5.x );
	vec3 c7 = s5.yzw;
	vec3 c8 = s6.xyz;
	float x = worldNormal.x, y = worldNormal.y, z = worldNormal.z;
	vec3 result = c0 * 0.886227;
	result += c1 * 2.0 * 0.511664 * y;
	result += c2 * 2.0 * 0.511664 * z;
	result += c3 * 2.0 * 0.511664 * x;
	result += c4 * 2.0 * 0.429043 * x * y;
	result += c5 * 2.0 * 0.429043 * y * z;
	result += c6 * ( 0.743125 * z * z - 0.247708 );
	result += c7 * 2.0 * 0.429043 * x * z;
	result += c8 * 0.429043 * ( x * x - y * y );
	return max( result, vec3( 0.0 ) );
}
#endif`,Fv=`#if defined( USE_LOGARITHMIC_DEPTH_BUFFER )
	gl_FragDepth = vIsPerspective == 0.0 ? gl_FragCoord.z : log2( vFragDepth ) * logDepthBufFC * 0.5;
#endif`,kv=`#if defined( USE_LOGARITHMIC_DEPTH_BUFFER )
	uniform float logDepthBufFC;
	varying float vFragDepth;
	varying float vIsPerspective;
#endif`,zv=`#ifdef USE_LOGARITHMIC_DEPTH_BUFFER
	varying float vFragDepth;
	varying float vIsPerspective;
#endif`,Ov=`#ifdef USE_LOGARITHMIC_DEPTH_BUFFER
	vFragDepth = 1.0 + gl_Position.w;
	vIsPerspective = float( isPerspectiveMatrix( projectionMatrix ) );
#endif`,Bv=`#ifdef USE_MAP
	vec4 sampledDiffuseColor = texture2D( map, vMapUv );
	#ifdef DECODE_VIDEO_TEXTURE
		sampledDiffuseColor = sRGBTransferEOTF( sampledDiffuseColor );
	#endif
	diffuseColor *= sampledDiffuseColor;
#endif`,Hv=`#ifdef USE_MAP
	uniform sampler2D map;
#endif`,Vv=`#if defined( USE_MAP ) || defined( USE_ALPHAMAP )
	#if defined( USE_POINTS_UV )
		vec2 uv = vUv;
	#else
		vec2 uv = ( uvTransform * vec3( gl_PointCoord.x, 1.0 - gl_PointCoord.y, 1 ) ).xy;
	#endif
#endif
#ifdef USE_MAP
	diffuseColor *= texture2D( map, uv );
#endif
#ifdef USE_ALPHAMAP
	diffuseColor.a *= texture2D( alphaMap, uv ).g;
#endif`,Gv=`#if defined( USE_POINTS_UV )
	varying vec2 vUv;
#else
	#if defined( USE_MAP ) || defined( USE_ALPHAMAP )
		uniform mat3 uvTransform;
	#endif
#endif
#ifdef USE_MAP
	uniform sampler2D map;
#endif
#ifdef USE_ALPHAMAP
	uniform sampler2D alphaMap;
#endif`,Wv=`float metalnessFactor = metalness;
#ifdef USE_METALNESSMAP
	vec4 texelMetalness = texture2D( metalnessMap, vMetalnessMapUv );
	metalnessFactor *= texelMetalness.b;
#endif`,Xv=`#ifdef USE_METALNESSMAP
	uniform sampler2D metalnessMap;
#endif`,qv=`#ifdef USE_INSTANCING_MORPH
	float morphTargetInfluences[ MORPHTARGETS_COUNT ];
	float morphTargetBaseInfluence = texelFetch( morphTexture, ivec2( 0, gl_InstanceID ), 0 ).r;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		morphTargetInfluences[i] =  texelFetch( morphTexture, ivec2( i + 1, gl_InstanceID ), 0 ).r;
	}
#endif`,Yv=`#if defined( USE_MORPHCOLORS )
	#if defined( USE_COLOR_ALPHA )
		vColor *= morphTargetBaseInfluence;
	#elif defined( USE_COLOR )
		vColor.rgb *= morphTargetBaseInfluence;
	#endif
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		#if defined( USE_COLOR_ALPHA )
			if ( morphTargetInfluences[ i ] != 0.0 ) vColor += getMorph( gl_VertexID, i, 2 ) * morphTargetInfluences[ i ];
		#elif defined( USE_COLOR )
			if ( morphTargetInfluences[ i ] != 0.0 ) vColor.rgb += getMorph( gl_VertexID, i, 2 ).rgb * morphTargetInfluences[ i ];
		#endif
	}
#endif`,Zv=`#ifdef USE_MORPHNORMALS
	objectNormal *= morphTargetBaseInfluence;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		if ( morphTargetInfluences[ i ] != 0.0 ) objectNormal += getMorph( gl_VertexID, i, 1 ).xyz * morphTargetInfluences[ i ];
	}
#endif`,Kv=`#ifdef USE_MORPHTARGETS
	#ifndef USE_INSTANCING_MORPH
		uniform float morphTargetBaseInfluence;
		uniform float morphTargetInfluences[ MORPHTARGETS_COUNT ];
	#endif
	uniform sampler2DArray morphTargetsTexture;
	uniform ivec2 morphTargetsTextureSize;
	vec4 getMorph( const in int vertexIndex, const in int morphTargetIndex, const in int offset ) {
		int texelIndex = vertexIndex * MORPHTARGETS_TEXTURE_STRIDE + offset;
		int y = texelIndex / morphTargetsTextureSize.x;
		int x = texelIndex - y * morphTargetsTextureSize.x;
		ivec3 morphUV = ivec3( x, y, morphTargetIndex );
		return texelFetch( morphTargetsTexture, morphUV, 0 );
	}
#endif`,jv=`#ifdef USE_MORPHTARGETS
	transformed *= morphTargetBaseInfluence;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		if ( morphTargetInfluences[ i ] != 0.0 ) transformed += getMorph( gl_VertexID, i, 0 ).xyz * morphTargetInfluences[ i ];
	}
#endif`,$v=`float faceDirection = gl_FrontFacing ? 1.0 : - 1.0;
#ifdef FLAT_SHADED
	vec3 fdx = dFdx( vViewPosition );
	vec3 fdy = dFdy( vViewPosition );
	vec3 normal = normalize( cross( fdx, fdy ) );
#else
	vec3 normal = normalize( vNormal );
	#ifdef DOUBLE_SIDED
		normal *= faceDirection;
	#endif
#endif
#if defined( USE_NORMALMAP_TANGENTSPACE ) || defined( USE_CLEARCOAT_NORMALMAP ) || defined( USE_ANISOTROPY )
	#ifdef USE_TANGENT
		mat3 tbn = mat3( normalize( vTangent ), normalize( vBitangent ), normal );
	#else
		mat3 tbn = getTangentFrame( - vViewPosition, normal,
		#if defined( USE_NORMALMAP )
			vNormalMapUv
		#elif defined( USE_CLEARCOAT_NORMALMAP )
			vClearcoatNormalMapUv
		#else
			vUv
		#endif
		);
	#endif
	#ifdef DOUBLE_SIDED
		tbn[0] *= faceDirection;
		tbn[1] *= faceDirection;
	#endif
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	#ifdef USE_TANGENT
		mat3 tbn2 = mat3( normalize( vTangent ), normalize( vBitangent ), normal );
	#else
		mat3 tbn2 = getTangentFrame( - vViewPosition, normal, vClearcoatNormalMapUv );
	#endif
	#ifdef DOUBLE_SIDED
		tbn2[0] *= faceDirection;
		tbn2[1] *= faceDirection;
	#endif
#endif
vec3 nonPerturbedNormal = normal;`,Jv=`#ifdef USE_NORMALMAP_OBJECTSPACE
	normal = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;
	#ifdef FLIP_SIDED
		normal = - normal;
	#endif
	#ifdef DOUBLE_SIDED
		normal = normal * faceDirection;
	#endif
	normal = normalize( normalMatrix * normal );
#elif defined( USE_NORMALMAP_TANGENTSPACE )
	vec3 mapN = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;
	#if defined( USE_PACKED_NORMALMAP )
		mapN = vec3( mapN.xy, sqrt( saturate( 1.0 - dot( mapN.xy, mapN.xy ) ) ) );
	#endif
	mapN.xy *= normalScale;
	normal = normalize( tbn * mapN );
#elif defined( USE_BUMPMAP )
	normal = perturbNormalArb( - vViewPosition, normal, dHdxy_fwd(), faceDirection );
#endif`,Qv=`#ifndef FLAT_SHADED
	varying vec3 vNormal;
	#ifdef USE_TANGENT
		varying vec3 vTangent;
		varying vec3 vBitangent;
	#endif
#endif`,ex=`#ifndef FLAT_SHADED
	varying vec3 vNormal;
	#ifdef USE_TANGENT
		varying vec3 vTangent;
		varying vec3 vBitangent;
	#endif
#endif`,tx=`#ifndef FLAT_SHADED
	vNormal = normalize( transformedNormal );
	#ifdef USE_TANGENT
		vTangent = normalize( transformedTangent );
		vBitangent = normalize( cross( vNormal, vTangent ) * tangent.w );
		#ifdef FLIP_SIDED
			vBitangent = - vBitangent;
		#endif
	#endif
#endif`,ix=`#ifdef USE_NORMALMAP
	uniform sampler2D normalMap;
	uniform vec2 normalScale;
#endif
#ifdef USE_NORMALMAP_OBJECTSPACE
	uniform mat3 normalMatrix;
#endif
#if ! defined ( USE_TANGENT ) && ( defined ( USE_NORMALMAP_TANGENTSPACE ) || defined ( USE_CLEARCOAT_NORMALMAP ) || defined( USE_ANISOTROPY ) )
	mat3 getTangentFrame( vec3 eye_pos, vec3 surf_norm, vec2 uv ) {
		vec3 q0 = dFdx( eye_pos.xyz );
		vec3 q1 = dFdy( eye_pos.xyz );
		vec2 st0 = dFdx( uv.st );
		vec2 st1 = dFdy( uv.st );
		vec3 N = surf_norm;
		vec3 q1perp = cross( q1, N );
		vec3 q0perp = cross( N, q0 );
		vec3 T = q1perp * st0.x + q0perp * st1.x;
		vec3 B = q1perp * st0.y + q0perp * st1.y;
		float det = max( dot( T, T ), dot( B, B ) );
		float scale = ( det == 0.0 ) ? 0.0 : inversesqrt( det );
		return mat3( T * scale, B * scale, N );
	}
#endif`,nx=`#ifdef USE_CLEARCOAT
	vec3 clearcoatNormal = nonPerturbedNormal;
#endif`,sx=`#ifdef USE_CLEARCOAT_NORMALMAP
	vec3 clearcoatMapN = texture2D( clearcoatNormalMap, vClearcoatNormalMapUv ).xyz * 2.0 - 1.0;
	clearcoatMapN.xy *= clearcoatNormalScale;
	clearcoatNormal = normalize( tbn2 * clearcoatMapN );
#endif`,rx=`#ifdef USE_CLEARCOATMAP
	uniform sampler2D clearcoatMap;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	uniform sampler2D clearcoatNormalMap;
	uniform vec2 clearcoatNormalScale;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	uniform sampler2D clearcoatRoughnessMap;
#endif`,ox=`#ifdef USE_IRIDESCENCEMAP
	uniform sampler2D iridescenceMap;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	uniform sampler2D iridescenceThicknessMap;
#endif`,ax=`#ifdef OPAQUE
diffuseColor.a = 1.0;
#endif
#ifdef USE_TRANSMISSION
diffuseColor.a *= material.transmissionAlpha;
#endif
gl_FragColor = vec4( outgoingLight, diffuseColor.a );`,lx=`vec3 packNormalToRGB( const in vec3 normal ) {
	return normalize( normal ) * 0.5 + 0.5;
}
vec3 unpackRGBToNormal( const in vec3 rgb ) {
	return 2.0 * rgb.xyz - 1.0;
}
const float PackUpscale = 256. / 255.;const float UnpackDownscale = 255. / 256.;const float ShiftRight8 = 1. / 256.;
const float Inv255 = 1. / 255.;
const vec4 PackFactors = vec4( 1.0, 256.0, 256.0 * 256.0, 256.0 * 256.0 * 256.0 );
const vec2 UnpackFactors2 = vec2( UnpackDownscale, 1.0 / PackFactors.g );
const vec3 UnpackFactors3 = vec3( UnpackDownscale / PackFactors.rg, 1.0 / PackFactors.b );
const vec4 UnpackFactors4 = vec4( UnpackDownscale / PackFactors.rgb, 1.0 / PackFactors.a );
vec4 packDepthToRGBA( const in float v ) {
	if( v <= 0.0 )
		return vec4( 0., 0., 0., 0. );
	if( v >= 1.0 )
		return vec4( 1., 1., 1., 1. );
	float vuf;
	float af = modf( v * PackFactors.a, vuf );
	float bf = modf( vuf * ShiftRight8, vuf );
	float gf = modf( vuf * ShiftRight8, vuf );
	return vec4( vuf * Inv255, gf * PackUpscale, bf * PackUpscale, af );
}
vec3 packDepthToRGB( const in float v ) {
	if( v <= 0.0 )
		return vec3( 0., 0., 0. );
	if( v >= 1.0 )
		return vec3( 1., 1., 1. );
	float vuf;
	float bf = modf( v * PackFactors.b, vuf );
	float gf = modf( vuf * ShiftRight8, vuf );
	return vec3( vuf * Inv255, gf * PackUpscale, bf );
}
vec2 packDepthToRG( const in float v ) {
	if( v <= 0.0 )
		return vec2( 0., 0. );
	if( v >= 1.0 )
		return vec2( 1., 1. );
	float vuf;
	float gf = modf( v * 256., vuf );
	return vec2( vuf * Inv255, gf );
}
float unpackRGBAToDepth( const in vec4 v ) {
	return dot( v, UnpackFactors4 );
}
float unpackRGBToDepth( const in vec3 v ) {
	return dot( v, UnpackFactors3 );
}
float unpackRGToDepth( const in vec2 v ) {
	return v.r * UnpackFactors2.r + v.g * UnpackFactors2.g;
}
vec4 pack2HalfToRGBA( const in vec2 v ) {
	vec4 r = vec4( v.x, fract( v.x * 255.0 ), v.y, fract( v.y * 255.0 ) );
	return vec4( r.x - r.y / 255.0, r.y, r.z - r.w / 255.0, r.w );
}
vec2 unpackRGBATo2Half( const in vec4 v ) {
	return vec2( v.x + ( v.y / 255.0 ), v.z + ( v.w / 255.0 ) );
}
float viewZToOrthographicDepth( const in float viewZ, const in float near, const in float far ) {
	return ( viewZ + near ) / ( near - far );
}
float orthographicDepthToViewZ( const in float depth, const in float near, const in float far ) {
	#ifdef USE_REVERSED_DEPTH_BUFFER
	
		return depth * ( far - near ) - far;
	#else
		return depth * ( near - far ) - near;
	#endif
}
float viewZToPerspectiveDepth( const in float viewZ, const in float near, const in float far ) {
	return ( ( near + viewZ ) * far ) / ( ( far - near ) * viewZ );
}
float perspectiveDepthToViewZ( const in float depth, const in float near, const in float far ) {
	
	#ifdef USE_REVERSED_DEPTH_BUFFER
		return ( near * far ) / ( ( near - far ) * depth - near );
	#else
		return ( near * far ) / ( ( far - near ) * depth - far );
	#endif
}`,cx=`#ifdef PREMULTIPLIED_ALPHA
	gl_FragColor.rgb *= gl_FragColor.a;
#endif`,hx=`vec4 mvPosition = vec4( transformed, 1.0 );
#ifdef USE_BATCHING
	mvPosition = batchingMatrix * mvPosition;
#endif
#ifdef USE_INSTANCING
	mvPosition = instanceMatrix * mvPosition;
#endif
mvPosition = modelViewMatrix * mvPosition;
gl_Position = projectionMatrix * mvPosition;`,ux=`#ifdef DITHERING
	gl_FragColor.rgb = dithering( gl_FragColor.rgb );
#endif`,dx=`#ifdef DITHERING
	vec3 dithering( vec3 color ) {
		float grid_position = rand( gl_FragCoord.xy );
		vec3 dither_shift_RGB = vec3( 0.25 / 255.0, -0.25 / 255.0, 0.25 / 255.0 );
		dither_shift_RGB = mix( 2.0 * dither_shift_RGB, -2.0 * dither_shift_RGB, grid_position );
		return color + dither_shift_RGB;
	}
#endif`,fx=`float roughnessFactor = roughness;
#ifdef USE_ROUGHNESSMAP
	vec4 texelRoughness = texture2D( roughnessMap, vRoughnessMapUv );
	roughnessFactor *= texelRoughness.g;
#endif`,px=`#ifdef USE_ROUGHNESSMAP
	uniform sampler2D roughnessMap;
#endif`,mx=`#if NUM_SPOT_LIGHT_COORDS > 0
	varying vec4 vSpotLightCoord[ NUM_SPOT_LIGHT_COORDS ];
#endif
#if NUM_SPOT_LIGHT_MAPS > 0
	uniform sampler2D spotLightMap[ NUM_SPOT_LIGHT_MAPS ];
#endif
#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
		#define SUN_LIGHT_CASCADES 2
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow sunShadowMap[ NUM_SUN_LIGHT_SHADOWS ];
		#else
			uniform sampler2D sunShadowMap[ NUM_SUN_LIGHT_SHADOWS ];
		#endif
		uniform mat4 sunShadowMatrix[ NUM_SUN_LIGHT_SHADOWS * SUN_LIGHT_CASCADES ];
		uniform vec4 sunShadowCascade[ NUM_SUN_LIGHT_SHADOWS * SUN_LIGHT_CASCADES ];
		varying vec4 vSunShadowWorldPosition;
		varying vec3 vSunShadowWorldNormal;
		struct SunLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SunLightShadow sunLightShadows[ NUM_SUN_LIGHT_SHADOWS ];
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow directionalShadowMap[ NUM_DIR_LIGHT_SHADOWS ];
		#else
			uniform sampler2D directionalShadowMap[ NUM_DIR_LIGHT_SHADOWS ];
		#endif
		varying vec4 vDirectionalShadowCoord[ NUM_DIR_LIGHT_SHADOWS ];
		struct DirectionalLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform DirectionalLightShadow directionalLightShadows[ NUM_DIR_LIGHT_SHADOWS ];
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow spotShadowMap[ NUM_SPOT_LIGHT_SHADOWS ];
		#else
			uniform sampler2D spotShadowMap[ NUM_SPOT_LIGHT_SHADOWS ];
		#endif
		struct SpotLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SpotLightShadow spotLightShadows[ NUM_SPOT_LIGHT_SHADOWS ];
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform samplerCubeShadow pointShadowMap[ NUM_POINT_LIGHT_SHADOWS ];
		#elif defined( SHADOWMAP_TYPE_BASIC )
			uniform samplerCube pointShadowMap[ NUM_POINT_LIGHT_SHADOWS ];
		#endif
		varying vec4 vPointShadowCoord[ NUM_POINT_LIGHT_SHADOWS ];
		struct PointLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
			float shadowCameraNear;
			float shadowCameraFar;
		};
		uniform PointLightShadow pointLightShadows[ NUM_POINT_LIGHT_SHADOWS ];
	#endif
	#if defined( SHADOWMAP_TYPE_PCF )
		float interleavedGradientNoise( vec2 position ) {
			return fract( 52.9829189 * fract( dot( position, vec2( 0.06711056, 0.00583715 ) ) ) );
		}
		vec2 vogelDiskSample( int sampleIndex, int samplesCount, float phi ) {
			const float goldenAngle = 2.399963229728653;
			float r = sqrt( ( float( sampleIndex ) + 0.5 ) / float( samplesCount ) );
			float theta = float( sampleIndex ) * goldenAngle + phi;
			return vec2( cos( theta ), sin( theta ) ) * r;
		}
	#endif
	#if defined( SHADOWMAP_TYPE_PCF )
		float getShadow( sampler2DShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				vec2 texelSize = vec2( 1.0 ) / shadowMapSize;
				vec2 radius = shadowRadius * texelSize;
				float phi = interleavedGradientNoise( gl_FragCoord.xy ) * PI2;
				shadow = (
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 0, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 1, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 2, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 3, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 4, 5, phi ) * radius, shadowCoord.z ) )
				) * 0.2;
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#elif defined( SHADOWMAP_TYPE_VSM )
		float getShadow( sampler2D shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				vec2 distribution = texture2D( shadowMap, shadowCoord.xy ).rg;
				float mean = distribution.x;
				float variance = distribution.y * distribution.y;
				#ifdef USE_REVERSED_DEPTH_BUFFER
					float hard_shadow = step( mean, shadowCoord.z );
				#else
					float hard_shadow = step( shadowCoord.z, mean );
				#endif
				
				if ( hard_shadow == 1.0 ) {
					shadow = 1.0;
				} else {
					variance = max( variance, 0.0000001 );
					float d = shadowCoord.z - mean;
					float p_max = variance / ( variance + d * d );
					p_max = clamp( ( p_max - 0.3 ) / 0.65, 0.0, 1.0 );
					shadow = max( hard_shadow, p_max );
				}
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#else
		float getShadow( sampler2D shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				float depth = texture2D( shadowMap, shadowCoord.xy ).r;
				#ifdef USE_REVERSED_DEPTH_BUFFER
					shadow = step( depth, shadowCoord.z );
				#else
					shadow = step( shadowCoord.z, depth );
				#endif
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#endif
	#if NUM_SUN_LIGHT_SHADOWS > 0
		float getSunShadow(
			#if defined( SHADOWMAP_TYPE_PCF )
				sampler2DShadow shadowMap,
			#else
				sampler2D shadowMap,
			#endif
			SunLightShadow sunLightShadow,
			int shadowIndex
		) {
			vec4 shadowWorldPosition = vec4( vSunShadowWorldPosition.xyz + vSunShadowWorldNormal * sunLightShadow.shadowNormalBias, 1.0 );
			float viewDepth = vSunShadowWorldPosition.w;
			int cascadeOffset = shadowIndex * SUN_LIGHT_CASCADES;
			float shadow = 1.0;
			for ( int i = SUN_LIGHT_CASCADES - 1; i >= 0; i -- ) {
				vec4 cascade = sunShadowCascade[ cascadeOffset + i ];
				if ( viewDepth >= cascade.x && viewDepth < cascade.y ) {
					float cascadeShadow = getShadow(
						shadowMap,
						sunLightShadow.shadowMapSize,
						sunLightShadow.shadowIntensity,
						sunLightShadow.shadowBias,
						sunLightShadow.shadowRadius,
						sunShadowMatrix[ cascadeOffset + i ] * shadowWorldPosition
					);
					shadow = mix( cascadeShadow, shadow, smoothstep( cascade.z, cascade.y, viewDepth ) );
				}
			}
			return shadow;
		}
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
	#if defined( SHADOWMAP_TYPE_PCF )
	float getPointShadow( samplerCubeShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord, float shadowCameraNear, float shadowCameraFar ) {
		float shadow = 1.0;
		vec3 lightToPosition = shadowCoord.xyz;
		vec3 bd3D = normalize( lightToPosition );
		vec3 absVec = abs( lightToPosition );
		float viewSpaceZ = max( max( absVec.x, absVec.y ), absVec.z );
		if ( viewSpaceZ - shadowCameraFar <= 0.0 && viewSpaceZ - shadowCameraNear >= 0.0 ) {
			float lightDistance = length( lightToPosition );
			float depthRange = shadowCameraFar - shadowCameraNear;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				float depthA = - shadowCameraNear / depthRange - shadowBias;
				float depthB = shadowCameraNear * shadowCameraFar / ( depthRange * lightDistance );
			#else
				float depthA = shadowCameraFar / depthRange + shadowBias;
				float depthB = - shadowCameraNear * shadowCameraFar / ( depthRange * lightDistance );
			#endif
			float texelSize = shadowRadius / shadowMapSize.x;
			vec3 absDir = abs( bd3D );
			vec3 tangent = absDir.x > absDir.z ? vec3( 0.0, 1.0, 0.0 ) : vec3( 1.0, 0.0, 0.0 );
			tangent = normalize( cross( bd3D, tangent ) );
			vec3 bitangent = cross( bd3D, tangent );
			float phi = interleavedGradientNoise( gl_FragCoord.xy ) * PI2;
			shadow = 0.0;
			for ( int i = 0; i < 5; i ++ ) {
				vec2 offset = vogelDiskSample( i, 5, phi );
				vec3 direction = bd3D + ( tangent * offset.x + bitangent * offset.y ) * texelSize;
				vec3 absDirection = abs( direction );
				float dp = depthA + depthB / max( max( absDirection.x, absDirection.y ), absDirection.z );
				shadow += texture( shadowMap, vec4( direction, dp ) );
			}
			shadow *= 0.2;
		}
		return mix( 1.0, shadow, shadowIntensity );
	}
	#elif defined( SHADOWMAP_TYPE_BASIC )
	float getPointShadow( samplerCube shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord, float shadowCameraNear, float shadowCameraFar ) {
		float shadow = 1.0;
		vec3 lightToPosition = shadowCoord.xyz;
		vec3 absVec = abs( lightToPosition );
		float viewSpaceZ = max( max( absVec.x, absVec.y ), absVec.z );
		if ( viewSpaceZ - shadowCameraFar <= 0.0 && viewSpaceZ - shadowCameraNear >= 0.0 ) {
			float dp = ( shadowCameraFar * ( viewSpaceZ - shadowCameraNear ) ) / ( viewSpaceZ * ( shadowCameraFar - shadowCameraNear ) );
			dp += shadowBias;
			vec3 bd3D = normalize( lightToPosition );
			float depth = textureCube( shadowMap, bd3D ).r;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				depth = 1.0 - depth;
			#endif
			shadow = step( dp, depth );
		}
		return mix( 1.0, shadow, shadowIntensity );
	}
	#endif
	#endif
#endif`,gx=`#if NUM_SPOT_LIGHT_COORDS > 0
	uniform mat4 spotLightMatrix[ NUM_SPOT_LIGHT_COORDS ];
	varying vec4 vSpotLightCoord[ NUM_SPOT_LIGHT_COORDS ];
#endif
#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
		varying vec4 vSunShadowWorldPosition;
		varying vec3 vSunShadowWorldNormal;
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		uniform mat4 directionalShadowMatrix[ NUM_DIR_LIGHT_SHADOWS ];
		varying vec4 vDirectionalShadowCoord[ NUM_DIR_LIGHT_SHADOWS ];
		struct DirectionalLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform DirectionalLightShadow directionalLightShadows[ NUM_DIR_LIGHT_SHADOWS ];
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
		struct SpotLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SpotLightShadow spotLightShadows[ NUM_SPOT_LIGHT_SHADOWS ];
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		uniform mat4 pointShadowMatrix[ NUM_POINT_LIGHT_SHADOWS ];
		varying vec4 vPointShadowCoord[ NUM_POINT_LIGHT_SHADOWS ];
		struct PointLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
			float shadowCameraNear;
			float shadowCameraFar;
		};
		uniform PointLightShadow pointLightShadows[ NUM_POINT_LIGHT_SHADOWS ];
	#endif
#endif`,vx=`#if ( defined( USE_SHADOWMAP ) && ( NUM_DIR_LIGHT_SHADOWS > 0 || NUM_SUN_LIGHT_SHADOWS > 0 || NUM_POINT_LIGHT_SHADOWS > 0 ) ) || ( NUM_SPOT_LIGHT_COORDS > 0 )
	#ifdef HAS_NORMAL
		vec3 shadowWorldNormal = transformNormalByInverseViewMatrix( transformedNormal, viewMatrix );
	#else
		vec3 shadowWorldNormal = vec3( 0.0 );
	#endif
	vec4 shadowWorldPosition;
#endif
#if defined( USE_SHADOWMAP )
	#if NUM_SUN_LIGHT_SHADOWS > 0
		vSunShadowWorldPosition = vec4( worldPosition.xyz, - mvPosition.z );
		vSunShadowWorldNormal = shadowWorldNormal;
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
			shadowWorldPosition = worldPosition + vec4( shadowWorldNormal * directionalLightShadows[ i ].shadowNormalBias, 0 );
			vDirectionalShadowCoord[ i ] = directionalShadowMatrix[ i ] * shadowWorldPosition;
		}
		#pragma unroll_loop_end
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_POINT_LIGHT_SHADOWS; i ++ ) {
			shadowWorldPosition = worldPosition + vec4( shadowWorldNormal * pointLightShadows[ i ].shadowNormalBias, 0 );
			vPointShadowCoord[ i ] = pointShadowMatrix[ i ] * shadowWorldPosition;
		}
		#pragma unroll_loop_end
	#endif
#endif
#if NUM_SPOT_LIGHT_COORDS > 0
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_COORDS; i ++ ) {
		shadowWorldPosition = worldPosition;
		#if ( defined( USE_SHADOWMAP ) && UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
			shadowWorldPosition.xyz += shadowWorldNormal * spotLightShadows[ i ].shadowNormalBias;
		#endif
		vSpotLightCoord[ i ] = spotLightMatrix[ i ] * shadowWorldPosition;
	}
	#pragma unroll_loop_end
#endif`,xx=`float getShadowMask() {
	float shadow = 1.0;
	#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
	SunLightShadow sunLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SUN_LIGHT_SHADOWS; i ++ ) {
		sunLight = sunLightShadows[ i ];
		shadow *= receiveShadow ? getSunShadow( sunShadowMap[ i ], sunLight, UNROLLED_LOOP_INDEX ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
	DirectionalLightShadow directionalLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
		directionalLight = directionalLightShadows[ i ];
		shadow *= receiveShadow ? getShadow( directionalShadowMap[ i ], directionalLight.shadowMapSize, directionalLight.shadowIntensity, directionalLight.shadowBias, directionalLight.shadowRadius, vDirectionalShadowCoord[ i ] ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
	SpotLightShadow spotLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_SHADOWS; i ++ ) {
		spotLight = spotLightShadows[ i ];
		shadow *= receiveShadow ? getShadow( spotShadowMap[ i ], spotLight.shadowMapSize, spotLight.shadowIntensity, spotLight.shadowBias, spotLight.shadowRadius, vSpotLightCoord[ i ] ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0 && ( defined( SHADOWMAP_TYPE_PCF ) || defined( SHADOWMAP_TYPE_BASIC ) )
	PointLightShadow pointLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_POINT_LIGHT_SHADOWS; i ++ ) {
		pointLight = pointLightShadows[ i ];
		shadow *= receiveShadow ? getPointShadow( pointShadowMap[ i ], pointLight.shadowMapSize, pointLight.shadowIntensity, pointLight.shadowBias, pointLight.shadowRadius, vPointShadowCoord[ i ], pointLight.shadowCameraNear, pointLight.shadowCameraFar ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#endif
	return shadow;
}`,yx=`#ifdef USE_SKINNING
	mat4 boneMatX = getBoneMatrix( skinIndex.x );
	mat4 boneMatY = getBoneMatrix( skinIndex.y );
	mat4 boneMatZ = getBoneMatrix( skinIndex.z );
	mat4 boneMatW = getBoneMatrix( skinIndex.w );
#endif`,_x=`#ifdef USE_SKINNING
	uniform mat4 bindMatrix;
	uniform mat4 bindMatrixInverse;
	uniform highp sampler2D boneTexture;
	mat4 getBoneMatrix( const in float i ) {
		int size = textureSize( boneTexture, 0 ).x;
		int j = int( i ) * 4;
		int x = j % size;
		int y = j / size;
		vec4 v1 = texelFetch( boneTexture, ivec2( x, y ), 0 );
		vec4 v2 = texelFetch( boneTexture, ivec2( x + 1, y ), 0 );
		vec4 v3 = texelFetch( boneTexture, ivec2( x + 2, y ), 0 );
		vec4 v4 = texelFetch( boneTexture, ivec2( x + 3, y ), 0 );
		return mat4( v1, v2, v3, v4 );
	}
#endif`,Mx=`#ifdef USE_SKINNING
	vec4 skinVertex = bindMatrix * vec4( transformed, 1.0 );
	vec4 skinned = vec4( 0.0 );
	skinned += boneMatX * skinVertex * skinWeight.x;
	skinned += boneMatY * skinVertex * skinWeight.y;
	skinned += boneMatZ * skinVertex * skinWeight.z;
	skinned += boneMatW * skinVertex * skinWeight.w;
	transformed = ( bindMatrixInverse * skinned ).xyz;
#endif`,Sx=`#ifdef USE_SKINNING
	mat4 skinMatrix = mat4( 0.0 );
	skinMatrix += skinWeight.x * boneMatX;
	skinMatrix += skinWeight.y * boneMatY;
	skinMatrix += skinWeight.z * boneMatZ;
	skinMatrix += skinWeight.w * boneMatW;
	skinMatrix = bindMatrixInverse * skinMatrix * bindMatrix;
	objectNormal = vec4( skinMatrix * vec4( objectNormal, 0.0 ) ).xyz;
	#ifdef USE_TANGENT
		objectTangent = vec4( skinMatrix * vec4( objectTangent, 0.0 ) ).xyz;
	#endif
#endif`,bx=`float specularStrength;
#ifdef USE_SPECULARMAP
	vec4 texelSpecular = texture2D( specularMap, vSpecularMapUv );
	specularStrength = texelSpecular.r;
#else
	specularStrength = 1.0;
#endif`,wx=`#ifdef USE_SPECULARMAP
	uniform sampler2D specularMap;
#endif`,Tx=`#if defined( TONE_MAPPING )
	gl_FragColor.rgb = toneMapping( gl_FragColor.rgb );
#endif`,Ex=`#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
uniform float toneMappingExposure;
vec3 LinearToneMapping( vec3 color ) {
	return saturate( toneMappingExposure * color );
}
vec3 ReinhardToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	return saturate( color / ( vec3( 1.0 ) + color ) );
}
vec3 CineonToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	color = max( vec3( 0.0 ), color - 0.004 );
	return pow( ( color * ( 6.2 * color + 0.5 ) ) / ( color * ( 6.2 * color + 1.7 ) + 0.06 ), vec3( 2.2 ) );
}
vec3 RRTAndODTFit( vec3 v ) {
	vec3 a = v * ( v + 0.0245786 ) - 0.000090537;
	vec3 b = v * ( 0.983729 * v + 0.4329510 ) + 0.238081;
	return a / b;
}
vec3 ACESFilmicToneMapping( vec3 color ) {
	const mat3 ACESInputMat = mat3(
		vec3( 0.59719, 0.07600, 0.02840 ),		vec3( 0.35458, 0.90834, 0.13383 ),
		vec3( 0.04823, 0.01566, 0.83777 )
	);
	const mat3 ACESOutputMat = mat3(
		vec3(  1.60475, -0.10208, -0.00327 ),		vec3( -0.53108,  1.10813, -0.07276 ),
		vec3( -0.07367, -0.00605,  1.07602 )
	);
	color *= toneMappingExposure / 0.6;
	color = ACESInputMat * color;
	color = RRTAndODTFit( color );
	color = ACESOutputMat * color;
	return saturate( color );
}
const mat3 LINEAR_REC2020_TO_LINEAR_SRGB = mat3(
	vec3( 1.6605, - 0.1246, - 0.0182 ),
	vec3( - 0.5876, 1.1329, - 0.1006 ),
	vec3( - 0.0728, - 0.0083, 1.1187 )
);
const mat3 LINEAR_SRGB_TO_LINEAR_REC2020 = mat3(
	vec3( 0.6274, 0.0691, 0.0164 ),
	vec3( 0.3293, 0.9195, 0.0880 ),
	vec3( 0.0433, 0.0113, 0.8956 )
);
vec3 agxDefaultContrastApprox( vec3 x ) {
	vec3 x2 = x * x;
	vec3 x4 = x2 * x2;
	return + 15.5 * x4 * x2
		- 40.14 * x4 * x
		+ 31.96 * x4
		- 6.868 * x2 * x
		+ 0.4298 * x2
		+ 0.1191 * x
		- 0.00232;
}
vec3 AgXToneMapping( vec3 color ) {
	const mat3 AgXInsetMatrix = mat3(
		vec3( 0.856627153315983, 0.137318972929847, 0.11189821299995 ),
		vec3( 0.0951212405381588, 0.761241990602591, 0.0767994186031903 ),
		vec3( 0.0482516061458583, 0.101439036467562, 0.811302368396859 )
	);
	const mat3 AgXOutsetMatrix = mat3(
		vec3( 1.1271005818144368, - 0.1413297634984383, - 0.14132976349843826 ),
		vec3( - 0.11060664309660323, 1.157823702216272, - 0.11060664309660294 ),
		vec3( - 0.016493938717834573, - 0.016493938717834257, 1.2519364065950405 )
	);
	const float AgxMinEv = - 12.47393;	const float AgxMaxEv = 4.026069;
	color *= toneMappingExposure;
	color = LINEAR_SRGB_TO_LINEAR_REC2020 * color;
	color = AgXInsetMatrix * color;
	color = max( color, 1e-10 );	color = log2( color );
	color = ( color - AgxMinEv ) / ( AgxMaxEv - AgxMinEv );
	color = clamp( color, 0.0, 1.0 );
	color = agxDefaultContrastApprox( color );
	color = AgXOutsetMatrix * color;
	color = pow( max( vec3( 0.0 ), color ), vec3( 2.2 ) );
	color = LINEAR_REC2020_TO_LINEAR_SRGB * color;
	color = clamp( color, 0.0, 1.0 );
	return color;
}
vec3 NeutralToneMapping( vec3 color ) {
	const float StartCompression = 0.8 - 0.04;
	const float Desaturation = 0.15;
	color *= toneMappingExposure;
	float x = min( color.r, min( color.g, color.b ) );
	float offset = x < 0.08 ? x - 6.25 * x * x : 0.04;
	color -= offset;
	float peak = max( color.r, max( color.g, color.b ) );
	if ( peak < StartCompression ) return color;
	float d = 1. - StartCompression;
	float newPeak = 1. - d * d / ( peak + d - StartCompression );
	color *= newPeak / peak;
	float g = 1. - 1. / ( Desaturation * ( peak - newPeak ) + 1. );
	return mix( color, vec3( newPeak ), g );
}
vec3 CustomToneMapping( vec3 color ) { return color; }`,Ax=`#ifdef USE_TRANSMISSION
	material.transmission = transmission;
	material.transmissionAlpha = 1.0;
	material.thickness = thickness;
	material.attenuationDistance = attenuationDistance;
	material.attenuationColor = attenuationColor;
	#ifdef USE_TRANSMISSIONMAP
		material.transmission *= texture2D( transmissionMap, vTransmissionMapUv ).r;
	#endif
	#ifdef USE_THICKNESSMAP
		material.thickness *= texture2D( thicknessMap, vThicknessMapUv ).g;
	#endif
	vec3 pos = vWorldPosition;
	vec3 v = normalize( cameraPosition - pos );
	vec3 n = transformNormalByInverseViewMatrix( normal, viewMatrix );
	vec4 transmitted = getIBLVolumeRefraction(
		n, v, material.roughness, material.diffuseContribution, material.specularColorBlended, material.specularF90,
		pos, modelMatrix, viewMatrix, projectionMatrix, material.dispersion, material.ior, material.thickness,
		material.attenuationColor, material.attenuationDistance );
	material.transmissionAlpha = mix( material.transmissionAlpha, transmitted.a, material.transmission );
	totalDiffuse = mix( totalDiffuse, transmitted.rgb, material.transmission );
#endif`,Cx=`#ifdef USE_TRANSMISSION
	uniform float transmission;
	uniform float thickness;
	uniform float attenuationDistance;
	uniform vec3 attenuationColor;
	#ifdef USE_TRANSMISSIONMAP
		uniform sampler2D transmissionMap;
	#endif
	#ifdef USE_THICKNESSMAP
		uniform sampler2D thicknessMap;
	#endif
	uniform vec2 transmissionSamplerSize;
	uniform sampler2D transmissionSamplerMap;
	uniform mat4 modelMatrix;
	uniform mat4 projectionMatrix;
	varying vec3 vWorldPosition;
	float w0( float a ) {
		return ( 1.0 / 6.0 ) * ( a * ( a * ( - a + 3.0 ) - 3.0 ) + 1.0 );
	}
	float w1( float a ) {
		return ( 1.0 / 6.0 ) * ( a *  a * ( 3.0 * a - 6.0 ) + 4.0 );
	}
	float w2( float a ){
		return ( 1.0 / 6.0 ) * ( a * ( a * ( - 3.0 * a + 3.0 ) + 3.0 ) + 1.0 );
	}
	float w3( float a ) {
		return ( 1.0 / 6.0 ) * ( a * a * a );
	}
	float g0( float a ) {
		return w0( a ) + w1( a );
	}
	float g1( float a ) {
		return w2( a ) + w3( a );
	}
	float h0( float a ) {
		return - 1.0 + w1( a ) / ( w0( a ) + w1( a ) );
	}
	float h1( float a ) {
		return 1.0 + w3( a ) / ( w2( a ) + w3( a ) );
	}
	vec4 bicubic( sampler2D tex, vec2 uv, vec4 texelSize, float lod ) {
		uv = uv * texelSize.zw + 0.5;
		vec2 iuv = floor( uv );
		vec2 fuv = fract( uv );
		float g0x = g0( fuv.x );
		float g1x = g1( fuv.x );
		float h0x = h0( fuv.x );
		float h1x = h1( fuv.x );
		float h0y = h0( fuv.y );
		float h1y = h1( fuv.y );
		vec2 p0 = ( vec2( iuv.x + h0x, iuv.y + h0y ) - 0.5 ) * texelSize.xy;
		vec2 p1 = ( vec2( iuv.x + h1x, iuv.y + h0y ) - 0.5 ) * texelSize.xy;
		vec2 p2 = ( vec2( iuv.x + h0x, iuv.y + h1y ) - 0.5 ) * texelSize.xy;
		vec2 p3 = ( vec2( iuv.x + h1x, iuv.y + h1y ) - 0.5 ) * texelSize.xy;
		return g0( fuv.y ) * ( g0x * textureLod( tex, p0, lod ) + g1x * textureLod( tex, p1, lod ) ) +
			g1( fuv.y ) * ( g0x * textureLod( tex, p2, lod ) + g1x * textureLod( tex, p3, lod ) );
	}
	vec4 textureBicubic( sampler2D sampler, vec2 uv, float lod ) {
		vec2 fLodSize = vec2( textureSize( sampler, int( lod ) ) );
		vec2 cLodSize = vec2( textureSize( sampler, int( lod + 1.0 ) ) );
		vec2 fLodSizeInv = 1.0 / fLodSize;
		vec2 cLodSizeInv = 1.0 / cLodSize;
		vec4 fSample = bicubic( sampler, uv, vec4( fLodSizeInv, fLodSize ), floor( lod ) );
		vec4 cSample = bicubic( sampler, uv, vec4( cLodSizeInv, cLodSize ), ceil( lod ) );
		return mix( fSample, cSample, fract( lod ) );
	}
	vec3 getVolumeTransmissionRay( const in vec3 n, const in vec3 v, const in float thickness, const in float ior, const in mat4 modelMatrix ) {
		vec3 refractionVector = refract( - v, normalize( n ), 1.0 / ior );
		vec3 modelScale;
		modelScale.x = length( vec3( modelMatrix[ 0 ].xyz ) );
		modelScale.y = length( vec3( modelMatrix[ 1 ].xyz ) );
		modelScale.z = length( vec3( modelMatrix[ 2 ].xyz ) );
		return normalize( refractionVector ) * thickness * modelScale;
	}
	float applyIorToRoughness( const in float roughness, const in float ior ) {
		return roughness * clamp( ior * 2.0 - 2.0, 0.0, 1.0 );
	}
	vec4 getTransmissionSample( const in vec2 fragCoord, const in float roughness, const in float ior ) {
		float lod = log2( transmissionSamplerSize.x ) * applyIorToRoughness( roughness, ior );
		return textureBicubic( transmissionSamplerMap, fragCoord.xy, lod );
	}
	vec3 volumeAttenuation( const in float transmissionDistance, const in vec3 attenuationColor, const in float attenuationDistance ) {
		if ( isinf( attenuationDistance ) ) {
			return vec3( 1.0 );
		} else {
			vec3 attenuationCoefficient = -log( attenuationColor ) / attenuationDistance;
			vec3 transmittance = exp( - attenuationCoefficient * transmissionDistance );			return transmittance;
		}
	}
	vec4 getIBLVolumeRefraction( const in vec3 n, const in vec3 v, const in float roughness, const in vec3 diffuseColor,
		const in vec3 specularColor, const in float specularF90, const in vec3 position, const in mat4 modelMatrix,
		const in mat4 viewMatrix, const in mat4 projMatrix, const in float dispersion, const in float ior, const in float thickness,
		const in vec3 attenuationColor, const in float attenuationDistance ) {
		vec4 transmittedLight;
		vec3 transmittance;
		#ifdef USE_DISPERSION
			float halfSpread = ( ior - 1.0 ) * 0.025 * dispersion;
			vec3 iors = vec3( ior - halfSpread, ior, ior + halfSpread );
			for ( int i = 0; i < 3; i ++ ) {
				vec3 transmissionRay = getVolumeTransmissionRay( n, v, thickness, iors[ i ], modelMatrix );
				vec3 refractedRayExit = position + transmissionRay;
				vec4 ndcPos = projMatrix * viewMatrix * vec4( refractedRayExit, 1.0 );
				vec2 refractionCoords = ndcPos.xy / ndcPos.w;
				refractionCoords += 1.0;
				refractionCoords /= 2.0;
				vec4 transmissionSample = getTransmissionSample( refractionCoords, roughness, iors[ i ] );
				transmittedLight[ i ] = transmissionSample[ i ];
				transmittedLight.a += transmissionSample.a;
				transmittance[ i ] = diffuseColor[ i ] * volumeAttenuation( length( transmissionRay ), attenuationColor, attenuationDistance )[ i ];
			}
			transmittedLight.a /= 3.0;
		#else
			vec3 transmissionRay = getVolumeTransmissionRay( n, v, thickness, ior, modelMatrix );
			vec3 refractedRayExit = position + transmissionRay;
			vec4 ndcPos = projMatrix * viewMatrix * vec4( refractedRayExit, 1.0 );
			vec2 refractionCoords = ndcPos.xy / ndcPos.w;
			refractionCoords += 1.0;
			refractionCoords /= 2.0;
			transmittedLight = getTransmissionSample( refractionCoords, roughness, ior );
			transmittance = diffuseColor * volumeAttenuation( length( transmissionRay ), attenuationColor, attenuationDistance );
		#endif
		vec3 attenuatedColor = transmittance * transmittedLight.rgb;
		vec3 F = EnvironmentBRDF( n, v, specularColor, specularF90, roughness );
		float transmittanceFactor = ( transmittance.r + transmittance.g + transmittance.b ) / 3.0;
		return vec4( ( 1.0 - F ) * attenuatedColor, 1.0 - ( 1.0 - transmittedLight.a ) * transmittanceFactor );
	}
#endif`,Rx=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	varying vec2 vUv;
#endif
#ifdef USE_MAP
	varying vec2 vMapUv;
#endif
#ifdef USE_ALPHAMAP
	varying vec2 vAlphaMapUv;
#endif
#ifdef USE_LIGHTMAP
	varying vec2 vLightMapUv;
#endif
#ifdef USE_AOMAP
	varying vec2 vAoMapUv;
#endif
#ifdef USE_BUMPMAP
	varying vec2 vBumpMapUv;
#endif
#ifdef USE_NORMALMAP
	varying vec2 vNormalMapUv;
#endif
#ifdef USE_EMISSIVEMAP
	varying vec2 vEmissiveMapUv;
#endif
#ifdef USE_METALNESSMAP
	varying vec2 vMetalnessMapUv;
#endif
#ifdef USE_ROUGHNESSMAP
	varying vec2 vRoughnessMapUv;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	varying vec2 vDiffuseRoughnessMapUv;
#endif
#ifdef USE_ANISOTROPYMAP
	varying vec2 vAnisotropyMapUv;
#endif
#ifdef USE_CLEARCOATMAP
	varying vec2 vClearcoatMapUv;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	varying vec2 vClearcoatNormalMapUv;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	varying vec2 vClearcoatRoughnessMapUv;
#endif
#ifdef USE_IRIDESCENCEMAP
	varying vec2 vIridescenceMapUv;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	varying vec2 vIridescenceThicknessMapUv;
#endif
#ifdef USE_SHEEN_COLORMAP
	varying vec2 vSheenColorMapUv;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	varying vec2 vSheenRoughnessMapUv;
#endif
#ifdef USE_SPECULARMAP
	varying vec2 vSpecularMapUv;
#endif
#ifdef USE_SPECULAR_COLORMAP
	varying vec2 vSpecularColorMapUv;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	varying vec2 vSpecularIntensityMapUv;
#endif
#ifdef USE_TRANSMISSIONMAP
	uniform mat3 transmissionMapTransform;
	varying vec2 vTransmissionMapUv;
#endif
#ifdef USE_THICKNESSMAP
	uniform mat3 thicknessMapTransform;
	varying vec2 vThicknessMapUv;
#endif`,Px=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	varying vec2 vUv;
#endif
#ifdef USE_MAP
	uniform mat3 mapTransform;
	varying vec2 vMapUv;
#endif
#ifdef USE_ALPHAMAP
	uniform mat3 alphaMapTransform;
	varying vec2 vAlphaMapUv;
#endif
#ifdef USE_LIGHTMAP
	uniform mat3 lightMapTransform;
	varying vec2 vLightMapUv;
#endif
#ifdef USE_AOMAP
	uniform mat3 aoMapTransform;
	varying vec2 vAoMapUv;
#endif
#ifdef USE_BUMPMAP
	uniform mat3 bumpMapTransform;
	varying vec2 vBumpMapUv;
#endif
#ifdef USE_NORMALMAP
	uniform mat3 normalMapTransform;
	varying vec2 vNormalMapUv;
#endif
#ifdef USE_DISPLACEMENTMAP
	uniform mat3 displacementMapTransform;
	varying vec2 vDisplacementMapUv;
#endif
#ifdef USE_EMISSIVEMAP
	uniform mat3 emissiveMapTransform;
	varying vec2 vEmissiveMapUv;
#endif
#ifdef USE_METALNESSMAP
	uniform mat3 metalnessMapTransform;
	varying vec2 vMetalnessMapUv;
#endif
#ifdef USE_ROUGHNESSMAP
	uniform mat3 roughnessMapTransform;
	varying vec2 vRoughnessMapUv;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	uniform mat3 diffuseRoughnessMapTransform;
	varying vec2 vDiffuseRoughnessMapUv;
#endif
#ifdef USE_ANISOTROPYMAP
	uniform mat3 anisotropyMapTransform;
	varying vec2 vAnisotropyMapUv;
#endif
#ifdef USE_CLEARCOATMAP
	uniform mat3 clearcoatMapTransform;
	varying vec2 vClearcoatMapUv;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	uniform mat3 clearcoatNormalMapTransform;
	varying vec2 vClearcoatNormalMapUv;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	uniform mat3 clearcoatRoughnessMapTransform;
	varying vec2 vClearcoatRoughnessMapUv;
#endif
#ifdef USE_SHEEN_COLORMAP
	uniform mat3 sheenColorMapTransform;
	varying vec2 vSheenColorMapUv;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	uniform mat3 sheenRoughnessMapTransform;
	varying vec2 vSheenRoughnessMapUv;
#endif
#ifdef USE_IRIDESCENCEMAP
	uniform mat3 iridescenceMapTransform;
	varying vec2 vIridescenceMapUv;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	uniform mat3 iridescenceThicknessMapTransform;
	varying vec2 vIridescenceThicknessMapUv;
#endif
#ifdef USE_SPECULARMAP
	uniform mat3 specularMapTransform;
	varying vec2 vSpecularMapUv;
#endif
#ifdef USE_SPECULAR_COLORMAP
	uniform mat3 specularColorMapTransform;
	varying vec2 vSpecularColorMapUv;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	uniform mat3 specularIntensityMapTransform;
	varying vec2 vSpecularIntensityMapUv;
#endif
#ifdef USE_TRANSMISSIONMAP
	uniform mat3 transmissionMapTransform;
	varying vec2 vTransmissionMapUv;
#endif
#ifdef USE_THICKNESSMAP
	uniform mat3 thicknessMapTransform;
	varying vec2 vThicknessMapUv;
#endif`,Ix=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	vUv = vec3( uv, 1 ).xy;
#endif
#ifdef USE_MAP
	vMapUv = ( mapTransform * vec3( MAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ALPHAMAP
	vAlphaMapUv = ( alphaMapTransform * vec3( ALPHAMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_LIGHTMAP
	vLightMapUv = ( lightMapTransform * vec3( LIGHTMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_AOMAP
	vAoMapUv = ( aoMapTransform * vec3( AOMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_BUMPMAP
	vBumpMapUv = ( bumpMapTransform * vec3( BUMPMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_NORMALMAP
	vNormalMapUv = ( normalMapTransform * vec3( NORMALMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_DISPLACEMENTMAP
	vDisplacementMapUv = ( displacementMapTransform * vec3( DISPLACEMENTMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_EMISSIVEMAP
	vEmissiveMapUv = ( emissiveMapTransform * vec3( EMISSIVEMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_METALNESSMAP
	vMetalnessMapUv = ( metalnessMapTransform * vec3( METALNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ROUGHNESSMAP
	vRoughnessMapUv = ( roughnessMapTransform * vec3( ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	vDiffuseRoughnessMapUv = ( diffuseRoughnessMapTransform * vec3( DIFFUSE_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ANISOTROPYMAP
	vAnisotropyMapUv = ( anisotropyMapTransform * vec3( ANISOTROPYMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOATMAP
	vClearcoatMapUv = ( clearcoatMapTransform * vec3( CLEARCOATMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	vClearcoatNormalMapUv = ( clearcoatNormalMapTransform * vec3( CLEARCOAT_NORMALMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	vClearcoatRoughnessMapUv = ( clearcoatRoughnessMapTransform * vec3( CLEARCOAT_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_IRIDESCENCEMAP
	vIridescenceMapUv = ( iridescenceMapTransform * vec3( IRIDESCENCEMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	vIridescenceThicknessMapUv = ( iridescenceThicknessMapTransform * vec3( IRIDESCENCE_THICKNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SHEEN_COLORMAP
	vSheenColorMapUv = ( sheenColorMapTransform * vec3( SHEEN_COLORMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	vSheenRoughnessMapUv = ( sheenRoughnessMapTransform * vec3( SHEEN_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULARMAP
	vSpecularMapUv = ( specularMapTransform * vec3( SPECULARMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULAR_COLORMAP
	vSpecularColorMapUv = ( specularColorMapTransform * vec3( SPECULAR_COLORMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	vSpecularIntensityMapUv = ( specularIntensityMapTransform * vec3( SPECULAR_INTENSITYMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_TRANSMISSIONMAP
	vTransmissionMapUv = ( transmissionMapTransform * vec3( TRANSMISSIONMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_THICKNESSMAP
	vThicknessMapUv = ( thicknessMapTransform * vec3( THICKNESSMAP_UV, 1 ) ).xy;
#endif`,Dx=`#if defined( USE_ENVMAP ) || defined( DISTANCE ) || defined ( USE_SHADOWMAP ) || defined ( USE_TRANSMISSION ) || NUM_SPOT_LIGHT_COORDS > 0
	vec4 worldPosition = vec4( transformed, 1.0 );
	#ifdef USE_BATCHING
		worldPosition = batchingMatrix * worldPosition;
	#endif
	#ifdef USE_INSTANCING
		worldPosition = instanceMatrix * worldPosition;
	#endif
	worldPosition = modelMatrix * worldPosition;
#endif`,Lx=`varying vec2 vUv;
uniform mat3 uvTransform;
void main() {
	vUv = ( uvTransform * vec3( uv, 1 ) ).xy;
	gl_Position = vec4( position.xy, 1.0, 1.0 );
}`,Ux=`uniform sampler2D t2D;
uniform float backgroundIntensity;
varying vec2 vUv;
void main() {
	vec4 texColor = texture2D( t2D, vUv );
	#ifdef DECODE_VIDEO_TEXTURE
		texColor = vec4( mix( pow( texColor.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), texColor.rgb * 0.0773993808, vec3( lessThanEqual( texColor.rgb, vec3( 0.04045 ) ) ) ), texColor.w );
	#endif
	texColor.rgb *= backgroundIntensity;
	gl_FragColor = texColor;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Nx=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
	gl_Position.z = gl_Position.w;
}`,Fx=`uniform float backgroundBlurriness;
uniform float backgroundIntensity;
uniform mat3 backgroundRotation;
varying vec3 vWorldDirection;
#include <envmap_common_pars_fragment>
void main() {
	#ifdef ENVMAP_TYPE_PMREM
		vec4 texColor = textureLod( envMap, backgroundRotation * vWorldDirection, roughnessToMip( backgroundBlurriness ) );
	#else
		vec4 texColor = textureCube( envMap, backgroundRotation * vWorldDirection );
	#endif
	texColor.rgb *= backgroundIntensity;
	gl_FragColor = texColor;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,kx=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
	gl_Position.z = gl_Position.w;
}`,zx=`uniform samplerCube tCube;
uniform float tFlip;
uniform float opacity;
varying vec3 vWorldDirection;
void main() {
	vec4 texColor = textureCube( tCube, vec3( tFlip * vWorldDirection.x, vWorldDirection.yz ) );
	gl_FragColor = texColor;
	gl_FragColor.a *= opacity;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Ox=`#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
varying vec2 vHighPrecisionZW;
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <skinbase_vertex>
	#include <morphinstance_vertex>
	#ifdef USE_DISPLACEMENTMAP
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vHighPrecisionZW = gl_Position.zw;
}`,Bx=`#if DEPTH_PACKING == 3200
	uniform float opacity;
#endif
#include <common>
#include <packing>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
varying vec2 vHighPrecisionZW;
void main() {
	vec4 diffuseColor = vec4( 1.0 );
	#include <clipping_planes_fragment>
	#if DEPTH_PACKING == 3200
		diffuseColor.a = opacity;
	#endif
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <logdepthbuf_fragment>
	#ifdef USE_REVERSED_DEPTH_BUFFER
		float fragCoordZ = vHighPrecisionZW[ 0 ] / vHighPrecisionZW[ 1 ];
	#else
		float fragCoordZ = 0.5 * vHighPrecisionZW[ 0 ] / vHighPrecisionZW[ 1 ] + 0.5;
	#endif
	#if DEPTH_PACKING == 3200
		gl_FragColor = vec4( vec3( 1.0 - fragCoordZ ), opacity );
	#elif DEPTH_PACKING == 3201
		gl_FragColor = packDepthToRGBA( fragCoordZ );
	#elif DEPTH_PACKING == 3202
		gl_FragColor = vec4( packDepthToRGB( fragCoordZ ), 1.0 );
	#elif DEPTH_PACKING == 3203
		gl_FragColor = vec4( packDepthToRG( fragCoordZ ), 0.0, 1.0 );
	#endif
}`,Hx=`#define DISTANCE
varying vec3 vWorldPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <skinbase_vertex>
	#include <morphinstance_vertex>
	#ifdef USE_DISPLACEMENTMAP
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <worldpos_vertex>
	#include <clipping_planes_vertex>
	vWorldPosition = worldPosition.xyz;
}`,Vx=`#define DISTANCE
uniform vec3 referencePosition;
uniform float nearDistance;
uniform float farDistance;
varying vec3 vWorldPosition;
#include <common>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( 1.0 );
	#include <clipping_planes_fragment>
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	float dist = length( vWorldPosition - referencePosition );
	dist = ( dist - nearDistance ) / ( farDistance - nearDistance );
	dist = saturate( dist );
	gl_FragColor = vec4( dist, 0.0, 0.0, 1.0 );
}`,Gx=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
}`,Wx=`uniform sampler2D tEquirect;
varying vec3 vWorldDirection;
#include <common>
void main() {
	vec3 direction = normalize( vWorldDirection );
	vec2 sampleUV = equirectUv( direction );
	gl_FragColor = texture2D( tEquirect, sampleUV );
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Xx=`uniform float scale;
attribute float lineDistance;
varying float vLineDistance;
#include <common>
#include <uv_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	vLineDistance = scale * lineDistance;
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
}`,qx=`uniform vec3 diffuse;
uniform float opacity;
uniform float dashSize;
uniform float totalSize;
varying float vLineDistance;
#include <common>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	if ( mod( vLineDistance, totalSize ) > dashSize ) {
		discard;
	}
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,Yx=`#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#if defined ( USE_ENVMAP ) || defined ( USE_SKINNING )
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinbase_vertex>
		#include <skinnormal_vertex>
		#include <defaultnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <fog_vertex>
}`,Zx=`uniform vec3 diffuse;
uniform float opacity;
#ifndef FLAT_SHADED
	varying vec3 vNormal;
#endif
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <fog_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	#ifdef USE_LIGHTMAP
		vec4 lightMapTexel = texture2D( lightMap, vLightMapUv );
		reflectedLight.indirectDiffuse += lightMapTexel.rgb * lightMapIntensity * RECIPROCAL_PI;
	#else
		reflectedLight.indirectDiffuse += vec3( 1.0 );
	#endif
	#include <aomap_fragment>
	reflectedLight.indirectDiffuse *= diffuseColor.rgb;
	vec3 outgoingLight = reflectedLight.indirectDiffuse;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Kx=`#define LAMBERT
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,jx=`#define LAMBERT
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_lambert_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_lambert_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,$x=`#define MATCAP
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <color_pars_vertex>
#include <displacementmap_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
	vViewPosition = - mvPosition.xyz;
}`,Jx=`#define MATCAP
uniform vec3 diffuse;
uniform float opacity;
uniform sampler2D matcap;
varying vec3 vViewPosition;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <normal_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	vec3 viewDir = normalize( vViewPosition );
	vec3 x = normalize( vec3( viewDir.z, 0.0, - viewDir.x ) );
	vec3 y = cross( viewDir, x );
	vec2 uv = vec2( dot( x, normal ), dot( y, normal ) ) * 0.495 + 0.5;
	#ifdef USE_MATCAP
		vec4 matcapColor = texture2D( matcap, uv );
	#else
		vec4 matcapColor = vec4( vec3( mix( 0.2, 0.8, uv.y ) ), 1.0 );
	#endif
	vec3 outgoingLight = diffuseColor.rgb * matcapColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Qx=`#define NORMAL
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	varying vec3 vViewPosition;
#endif
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	vViewPosition = - mvPosition.xyz;
#endif
}`,ey=`#define NORMAL
uniform float opacity;
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	varying vec3 vViewPosition;
#endif
#include <uv_pars_fragment>
#include <normal_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( 0.0, 0.0, 0.0, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	gl_FragColor = vec4( normalize( normal ) * 0.5 + 0.5, diffuseColor.a );
	#ifdef OPAQUE
		gl_FragColor.a = 1.0;
	#endif
}`,ty=`#define PHONG
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,iy=`#define PHONG
uniform vec3 diffuse;
uniform vec3 emissive;
uniform vec3 specular;
uniform float shininess;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_phong_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_phong_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + reflectedLight.directSpecular + reflectedLight.indirectSpecular + totalEmissiveRadiance;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,ny=`#define STANDARD
varying vec3 vViewPosition;
#ifdef USE_TRANSMISSION
	varying vec3 vWorldPosition;
#endif
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
#ifdef USE_TRANSMISSION
	vWorldPosition = worldPosition.xyz;
#endif
}`,sy=`#define STANDARD
#ifdef PHYSICAL
	#define IOR
	#define USE_SPECULAR
#endif
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float roughness;
uniform float metalness;
uniform float opacity;
#ifdef IOR
	uniform float ior;
#endif
#ifdef USE_SPECULAR
	uniform float specularIntensity;
	uniform vec3 specularColor;
	#ifdef USE_SPECULAR_COLORMAP
		uniform sampler2D specularColorMap;
	#endif
	#ifdef USE_SPECULAR_INTENSITYMAP
		uniform sampler2D specularIntensityMap;
	#endif
#endif
#ifdef USE_CLEARCOAT
	uniform float clearcoat;
	uniform float clearcoatRoughness;
#endif
#ifdef USE_DIFFUSE_ROUGHNESS
	uniform float diffuseRoughness;
	#ifdef USE_DIFFUSE_ROUGHNESSMAP
		uniform sampler2D diffuseRoughnessMap;
	#endif
#endif
#ifdef USE_DISPERSION
	uniform float dispersion;
#endif
#ifdef USE_RETROREFLECTION
	uniform float retroreflectivity;
#endif
#ifdef USE_IRIDESCENCE
	uniform float iridescence;
	uniform float iridescenceIOR;
	uniform float iridescenceThicknessMinimum;
	uniform float iridescenceThicknessMaximum;
#endif
#ifdef USE_SHEEN
	uniform vec3 sheenColor;
	uniform float sheenRoughness;
	#ifdef USE_SHEEN_COLORMAP
		uniform sampler2D sheenColorMap;
	#endif
	#ifdef USE_SHEEN_ROUGHNESSMAP
		uniform sampler2D sheenRoughnessMap;
	#endif
#endif
#ifdef USE_ANISOTROPY
	uniform vec2 anisotropyVector;
	#ifdef USE_ANISOTROPYMAP
		uniform sampler2D anisotropyMap;
	#endif
#endif
varying vec3 vViewPosition;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <iridescence_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_physical_pars_fragment>
#include <transmission_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <clearcoat_pars_fragment>
#include <iridescence_pars_fragment>
#include <roughnessmap_pars_fragment>
#include <metalnessmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <roughnessmap_fragment>
	#include <metalnessmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <clearcoat_normal_fragment_begin>
	#include <clearcoat_normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_physical_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 totalDiffuse = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse;
	vec3 totalSpecular = reflectedLight.directSpecular + reflectedLight.indirectSpecular;
	#include <transmission_fragment>
	vec3 outgoingLight = totalDiffuse + totalSpecular + totalEmissiveRadiance;
	#ifdef USE_SHEEN
 
		outgoingLight = outgoingLight + sheenSpecularDirect + sheenSpecularIndirect;
 
 	#endif
	#ifdef USE_CLEARCOAT
		float dotNVcc = saturate( dot( geometryClearcoatNormal, geometryViewDir ) );
		vec3 Fcc = F_Schlick( material.clearcoatF0, material.clearcoatF90, dotNVcc );
		outgoingLight = outgoingLight * ( 1.0 - material.clearcoat * Fcc ) + ( clearcoatSpecularDirect + clearcoatSpecularIndirect ) * material.clearcoat;
	#endif
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,ry=`#define TOON
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,oy=`#define TOON
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <gradientmap_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_toon_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_toon_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,ay=`uniform float size;
uniform float scale;
#include <common>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
#ifdef USE_POINTS_UV
	varying vec2 vUv;
	uniform mat3 uvTransform;
#endif
void main() {
	#ifdef USE_POINTS_UV
		vUv = ( uvTransform * vec3( uv, 1 ) ).xy;
	#endif
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <project_vertex>
	gl_PointSize = size;
	#ifdef USE_SIZEATTENUATION
		bool isPerspective = isPerspectiveMatrix( projectionMatrix );
		if ( isPerspective ) gl_PointSize *= ( scale / - mvPosition.z );
	#endif
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <worldpos_vertex>
	#include <fog_vertex>
}`,ly=`uniform vec3 diffuse;
uniform float opacity;
#include <common>
#include <color_pars_fragment>
#include <map_particle_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_particle_fragment>
	#include <color_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,cy=`#include <common>
#include <batching_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <shadowmap_pars_vertex>
void main() {
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,hy=`uniform vec3 color;
uniform float opacity;
#include <common>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <logdepthbuf_pars_fragment>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
void main() {
	#include <logdepthbuf_fragment>
	gl_FragColor = vec4( color, opacity * ( 1.0 - getShadowMask() ) );
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,uy=`uniform float rotation;
uniform vec2 center;
#include <common>
#include <uv_pars_vertex>
#include <fog_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	vec4 mvPosition = modelViewMatrix[ 3 ];
	vec2 scale = vec2( length( modelMatrix[ 0 ].xyz ), length( modelMatrix[ 1 ].xyz ) );
	#ifndef USE_SIZEATTENUATION
		bool isPerspective = isPerspectiveMatrix( projectionMatrix );
		if ( isPerspective ) scale *= - mvPosition.z;
	#endif
	vec2 alignedPosition = ( position.xy - ( center - vec2( 0.5 ) ) ) * scale;
	vec2 rotatedPosition;
	rotatedPosition.x = cos( rotation ) * alignedPosition.x - sin( rotation ) * alignedPosition.y;
	rotatedPosition.y = sin( rotation ) * alignedPosition.x + cos( rotation ) * alignedPosition.y;
	mvPosition.xy += rotatedPosition;
	gl_Position = projectionMatrix * mvPosition;
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
}`,dy=`uniform vec3 diffuse;
uniform float opacity;
#include <common>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
}`,We={alphahash_fragment:U0,alphahash_pars_fragment:N0,alphamap_fragment:F0,alphamap_pars_fragment:k0,alphatest_fragment:z0,alphatest_pars_fragment:O0,aomap_fragment:B0,aomap_pars_fragment:H0,batching_pars_vertex:V0,batching_vertex:G0,begin_vertex:W0,beginnormal_vertex:X0,bsdfs:q0,iridescence_fragment:Y0,bumpmap_pars_fragment:Z0,clipping_planes_fragment:K0,clipping_planes_pars_fragment:j0,clipping_planes_pars_vertex:$0,clipping_planes_vertex:J0,color_fragment:Q0,color_pars_fragment:ev,color_pars_vertex:tv,color_vertex:iv,common:nv,defaultnormal_vertex:sv,displacementmap_pars_vertex:rv,displacementmap_vertex:ov,emissivemap_fragment:av,emissivemap_pars_fragment:lv,colorspace_fragment:cv,colorspace_pars_fragment:hv,envmap_fragment:uv,envmap_common_pars_fragment:dv,envmap_pars_fragment:fv,envmap_pars_vertex:pv,envmap_physical_pars_fragment:Tv,envmap_vertex:mv,fog_vertex:gv,fog_pars_vertex:vv,fog_fragment:xv,fog_pars_fragment:yv,gradientmap_pars_fragment:_v,lightmap_pars_fragment:Mv,lights_lambert_fragment:Sv,lights_lambert_pars_fragment:bv,lights_pars_begin:wv,lights_toon_fragment:Ev,lights_toon_pars_fragment:Av,lights_phong_fragment:Cv,lights_phong_pars_fragment:Rv,lights_physical_fragment:Pv,lights_physical_pars_fragment:Iv,lights_fragment_begin:Dv,lights_fragment_maps:Lv,lights_fragment_end:Uv,lightprobes_pars_fragment:Nv,logdepthbuf_fragment:Fv,logdepthbuf_pars_fragment:kv,logdepthbuf_pars_vertex:zv,logdepthbuf_vertex:Ov,map_fragment:Bv,map_pars_fragment:Hv,map_particle_fragment:Vv,map_particle_pars_fragment:Gv,metalnessmap_fragment:Wv,metalnessmap_pars_fragment:Xv,morphinstance_vertex:qv,morphcolor_vertex:Yv,morphnormal_vertex:Zv,morphtarget_pars_vertex:Kv,morphtarget_vertex:jv,normal_fragment_begin:$v,normal_fragment_maps:Jv,normal_pars_fragment:Qv,normal_pars_vertex:ex,normal_vertex:tx,normalmap_pars_fragment:ix,clearcoat_normal_fragment_begin:nx,clearcoat_normal_fragment_maps:sx,clearcoat_pars_fragment:rx,iridescence_pars_fragment:ox,opaque_fragment:ax,packing:lx,premultiplied_alpha_fragment:cx,project_vertex:hx,dithering_fragment:ux,dithering_pars_fragment:dx,roughnessmap_fragment:fx,roughnessmap_pars_fragment:px,shadowmap_pars_fragment:mx,shadowmap_pars_vertex:gx,shadowmap_vertex:vx,shadowmask_pars_fragment:xx,skinbase_vertex:yx,skinning_pars_vertex:_x,skinning_vertex:Mx,skinnormal_vertex:Sx,specularmap_fragment:bx,specularmap_pars_fragment:wx,tonemapping_fragment:Tx,tonemapping_pars_fragment:Ex,transmission_fragment:Ax,transmission_pars_fragment:Cx,uv_pars_fragment:Rx,uv_pars_vertex:Px,uv_vertex:Ix,worldpos_vertex:Dx,background_vert:Lx,background_frag:Ux,backgroundCube_vert:Nx,backgroundCube_frag:Fx,cube_vert:kx,cube_frag:zx,depth_vert:Ox,depth_frag:Bx,distance_vert:Hx,distance_frag:Vx,equirect_vert:Gx,equirect_frag:Wx,linedashed_vert:Xx,linedashed_frag:qx,meshbasic_vert:Yx,meshbasic_frag:Zx,meshlambert_vert:Kx,meshlambert_frag:jx,meshmatcap_vert:$x,meshmatcap_frag:Jx,meshnormal_vert:Qx,meshnormal_frag:ey,meshphong_vert:ty,meshphong_frag:iy,meshphysical_vert:ny,meshphysical_frag:sy,meshtoon_vert:ry,meshtoon_frag:oy,points_vert:ay,points_frag:ly,shadow_vert:cy,shadow_frag:hy,sprite_vert:uy,sprite_frag:dy},Me={common:{diffuse:{value:new L(16777215)},opacity:{value:1},map:{value:null},mapTransform:{value:new ze},alphaMap:{value:null},alphaMapTransform:{value:new ze},alphaTest:{value:0}},specularmap:{specularMap:{value:null},specularMapTransform:{value:new ze}},envmap:{envMap:{value:null},envMapRotation:{value:new ze},reflectivity:{value:1},ior:{value:1.5},refractionRatio:{value:.98},dfgLUT:{value:null}},aomap:{aoMap:{value:null},aoMapIntensity:{value:1},aoMapTransform:{value:new ze}},lightmap:{lightMap:{value:null},lightMapIntensity:{value:1},lightMapTransform:{value:new ze}},bumpmap:{bumpMap:{value:null},bumpMapTransform:{value:new ze},bumpScale:{value:1}},normalmap:{normalMap:{value:null},normalMapTransform:{value:new ze},normalScale:{value:new oe(1,1)}},displacementmap:{displacementMap:{value:null},displacementMapTransform:{value:new ze},displacementScale:{value:1},displacementBias:{value:0}},emissivemap:{emissiveMap:{value:null},emissiveMapTransform:{value:new ze}},metalnessmap:{metalnessMap:{value:null},metalnessMapTransform:{value:new ze}},roughnessmap:{roughnessMap:{value:null},roughnessMapTransform:{value:new ze}},gradientmap:{gradientMap:{value:null}},fog:{fogDensity:{value:25e-5},fogNear:{value:1},fogFar:{value:2e3},fogColor:{value:new L(16777215)}},lights:{ambientLightColor:{value:[]},lightProbe:{value:[]},sunLights:{value:[],properties:{direction:{},color:{}}},sunLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},sunShadowMatrix:{value:[]},sunShadowCascade:{value:[]},directionalLights:{value:[],properties:{direction:{},color:{}}},directionalLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},directionalShadowMatrix:{value:[]},spotLights:{value:[],properties:{color:{},position:{},direction:{},distance:{},coneCos:{},penumbraCos:{},decay:{}}},spotLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},spotLightMap:{value:[]},spotLightMatrix:{value:[]},pointLights:{value:[],properties:{color:{},position:{},decay:{},distance:{}}},pointLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{},shadowCameraNear:{},shadowCameraFar:{}}},pointShadowMatrix:{value:[]},hemisphereLights:{value:[],properties:{direction:{},skyColor:{},groundColor:{}}},rectAreaLights:{value:[],properties:{color:{},position:{},width:{},height:{}}},ltc_1:{value:null},ltc_2:{value:null},probesSH:{value:[]},probesMin:{value:[]},probesMax:{value:[]},probesResolution:{value:[]}},points:{diffuse:{value:new L(16777215)},opacity:{value:1},size:{value:1},scale:{value:1},map:{value:null},alphaMap:{value:null},alphaMapTransform:{value:new ze},alphaTest:{value:0},uvTransform:{value:new ze}},sprite:{diffuse:{value:new L(16777215)},opacity:{value:1},center:{value:new oe(.5,.5)},rotation:{value:0},map:{value:null},mapTransform:{value:new ze},alphaMap:{value:null},alphaMapTransform:{value:new ze},alphaTest:{value:0}}},Ki={basic:{uniforms:ni([Me.common,Me.specularmap,Me.envmap,Me.aomap,Me.lightmap,Me.fog]),vertexShader:We.meshbasic_vert,fragmentShader:We.meshbasic_frag},lambert:{uniforms:ni([Me.common,Me.specularmap,Me.envmap,Me.aomap,Me.lightmap,Me.emissivemap,Me.bumpmap,Me.normalmap,Me.displacementmap,Me.fog,Me.lights,{emissive:{value:new L(0)},envMapIntensity:{value:1}}]),vertexShader:We.meshlambert_vert,fragmentShader:We.meshlambert_frag},phong:{uniforms:ni([Me.common,Me.specularmap,Me.envmap,Me.aomap,Me.lightmap,Me.emissivemap,Me.bumpmap,Me.normalmap,Me.displacementmap,Me.fog,Me.lights,{emissive:{value:new L(0)},specular:{value:new L(1118481)},shininess:{value:30},envMapIntensity:{value:1}}]),vertexShader:We.meshphong_vert,fragmentShader:We.meshphong_frag},standard:{uniforms:ni([Me.common,Me.envmap,Me.aomap,Me.lightmap,Me.emissivemap,Me.bumpmap,Me.normalmap,Me.displacementmap,Me.roughnessmap,Me.metalnessmap,Me.fog,Me.lights,{emissive:{value:new L(0)},roughness:{value:1},metalness:{value:0},envMapIntensity:{value:1}}]),vertexShader:We.meshphysical_vert,fragmentShader:We.meshphysical_frag},toon:{uniforms:ni([Me.common,Me.aomap,Me.lightmap,Me.emissivemap,Me.bumpmap,Me.normalmap,Me.displacementmap,Me.gradientmap,Me.fog,Me.lights,{emissive:{value:new L(0)}}]),vertexShader:We.meshtoon_vert,fragmentShader:We.meshtoon_frag},matcap:{uniforms:ni([Me.common,Me.bumpmap,Me.normalmap,Me.displacementmap,Me.fog,{matcap:{value:null}}]),vertexShader:We.meshmatcap_vert,fragmentShader:We.meshmatcap_frag},points:{uniforms:ni([Me.points,Me.fog]),vertexShader:We.points_vert,fragmentShader:We.points_frag},dashed:{uniforms:ni([Me.common,Me.fog,{scale:{value:1},dashSize:{value:1},totalSize:{value:2}}]),vertexShader:We.linedashed_vert,fragmentShader:We.linedashed_frag},depth:{uniforms:ni([Me.common,Me.displacementmap]),vertexShader:We.depth_vert,fragmentShader:We.depth_frag},normal:{uniforms:ni([Me.common,Me.bumpmap,Me.normalmap,Me.displacementmap,{opacity:{value:1}}]),vertexShader:We.meshnormal_vert,fragmentShader:We.meshnormal_frag},sprite:{uniforms:ni([Me.sprite,Me.fog]),vertexShader:We.sprite_vert,fragmentShader:We.sprite_frag},background:{uniforms:{uvTransform:{value:new ze},t2D:{value:null},backgroundIntensity:{value:1}},vertexShader:We.background_vert,fragmentShader:We.background_frag},backgroundCube:{uniforms:{envMap:{value:null},backgroundBlurriness:{value:0},backgroundIntensity:{value:1},backgroundRotation:{value:new ze}},vertexShader:We.backgroundCube_vert,fragmentShader:We.backgroundCube_frag},cube:{uniforms:{tCube:{value:null},tFlip:{value:-1},opacity:{value:1}},vertexShader:We.cube_vert,fragmentShader:We.cube_frag},equirect:{uniforms:{tEquirect:{value:null}},vertexShader:We.equirect_vert,fragmentShader:We.equirect_frag},distance:{uniforms:ni([Me.common,Me.displacementmap,{referencePosition:{value:new P},nearDistance:{value:1},farDistance:{value:1e3}}]),vertexShader:We.distance_vert,fragmentShader:We.distance_frag},shadow:{uniforms:ni([Me.lights,Me.fog,{color:{value:new L(0)},opacity:{value:1}}]),vertexShader:We.shadow_vert,fragmentShader:We.shadow_frag}};Ki.physical={uniforms:ni([Ki.standard.uniforms,{clearcoat:{value:0},clearcoatMap:{value:null},clearcoatMapTransform:{value:new ze},clearcoatNormalMap:{value:null},clearcoatNormalMapTransform:{value:new ze},clearcoatNormalScale:{value:new oe(1,1)},clearcoatRoughness:{value:0},clearcoatRoughnessMap:{value:null},clearcoatRoughnessMapTransform:{value:new ze},diffuseRoughness:{value:0},diffuseRoughnessMap:{value:null},diffuseRoughnessMapTransform:{value:new ze},dispersion:{value:0},retroreflectivity:{value:0},iridescence:{value:0},iridescenceMap:{value:null},iridescenceMapTransform:{value:new ze},iridescenceIOR:{value:1.3},iridescenceThicknessMinimum:{value:100},iridescenceThicknessMaximum:{value:400},iridescenceThicknessMap:{value:null},iridescenceThicknessMapTransform:{value:new ze},sheen:{value:0},sheenColor:{value:new L(0)},sheenColorMap:{value:null},sheenColorMapTransform:{value:new ze},sheenRoughness:{value:1},sheenRoughnessMap:{value:null},sheenRoughnessMapTransform:{value:new ze},transmission:{value:0},transmissionMap:{value:null},transmissionMapTransform:{value:new ze},transmissionSamplerSize:{value:new oe},transmissionSamplerMap:{value:null},thickness:{value:0},thicknessMap:{value:null},thicknessMapTransform:{value:new ze},attenuationDistance:{value:0},attenuationColor:{value:new L(0)},specularColor:{value:new L(1,1,1)},specularColorMap:{value:null},specularColorMapTransform:{value:new ze},specularIntensity:{value:1},specularIntensityMap:{value:null},specularIntensityMapTransform:{value:new ze},anisotropyVector:{value:new oe},anisotropyMap:{value:null},anisotropyMapTransform:{value:new ze}}]),vertexShader:We.meshphysical_vert,fragmentShader:We.meshphysical_frag};var el={r:0,b:0,g:0},fy=new rt,Ld=new ze;Ld.set(-1,0,0,0,1,0,0,0,1);function py(i,e,t,n,s,r){let o=new L(0),a=s===!0?0:1,l,c,h=null,d=0,u=null;function f(y){let E=y.isScene===!0?y.background:null;if(E&&E.isTexture){let _=y.backgroundBlurriness>0;E=e.get(E,_)}return E}function g(y){let E=!1,_=f(y);_===null?m(o,a):_&&_.isColor&&(m(_,1),E=!0);let T=i.xr.getEnvironmentBlendMode();T==="additive"?t.buffers.color.setClear(0,0,0,1,r):T==="alpha-blend"&&t.buffers.color.setClear(0,0,0,0,r),(i.autoClear||E)&&(t.buffers.depth.setTest(!0),t.buffers.depth.setMask(!0),t.buffers.color.setMask(!0),i.clear(i.autoClearColor,i.autoClearDepth,i.autoClearStencil))}function x(y,E){let _=f(E);_&&_.isCubeTexture?(c===void 0&&(c=new Xe(new Nn(1,1,1),new ve({name:"BackgroundCubeMaterial",uniforms:ds(Ki.backgroundCube.uniforms),vertexShader:Ki.backgroundCube.vertexShader,fragmentShader:Ki.backgroundCube.fragmentShader,side:Zt,depthTest:!1,depthWrite:!1,fog:!1,allowOverride:!1})),c.geometry.deleteAttribute("normal"),c.geometry.deleteAttribute("uv"),c.onBeforeRender=function(T,w,v){this.matrixWorld.copyPosition(v.matrixWorld)},Object.defineProperty(c.material,"envMap",{get:function(){return this.uniforms.envMap.value}}),n.update(c)),c.material.uniforms.envMap.value=_,c.material.uniforms.backgroundBlurriness.value=E.backgroundBlurriness,c.material.uniforms.backgroundIntensity.value=E.backgroundIntensity,c.material.uniforms.backgroundRotation.value.setFromMatrix4(fy.makeRotationFromEuler(E.backgroundRotation)).transpose(),_.isRenderTargetTexture===!1&&c.material.uniforms.backgroundRotation.value.premultiply(Ld),c.material.toneMapped=Ye.getTransfer(_.colorSpace)!==st,(h!==_||d!==_.version||u!==i.toneMapping)&&(c.material.needsUpdate=!0,h=_,d=_.version,u=i.toneMapping),c.layers.enableAll(),y.unshift(c,c.geometry,c.material,0,0,null)):_&&_.isTexture&&(l===void 0&&(l=new Xe(new Tt(2,2),new ve({name:"BackgroundMaterial",uniforms:ds(Ki.background.uniforms),vertexShader:Ki.background.vertexShader,fragmentShader:Ki.background.fragmentShader,side:Yi,depthTest:!1,depthWrite:!1,fog:!1,allowOverride:!1})),l.geometry.deleteAttribute("normal"),Object.defineProperty(l.material,"map",{get:function(){return this.uniforms.t2D.value}}),n.update(l)),l.material.uniforms.t2D.value=_,l.material.uniforms.backgroundIntensity.value=E.backgroundIntensity,l.material.toneMapped=Ye.getTransfer(_.colorSpace)!==st,_.matrixAutoUpdate===!0&&_.updateMatrix(),l.material.uniforms.uvTransform.value.copy(_.matrix),(h!==_||d!==_.version||u!==i.toneMapping)&&(l.material.needsUpdate=!0,h=_,d=_.version,u=i.toneMapping),l.layers.enableAll(),y.unshift(l,l.geometry,l.material,0,0,null))}function m(y,E){y.getRGB(el,wc(i)),t.buffers.color.setClear(el.r,el.g,el.b,E,r)}function p(){c!==void 0&&(c.geometry.dispose(),c.material.dispose(),c=void 0),l!==void 0&&(l.geometry.dispose(),l.material.dispose(),l=void 0)}return{getClearColor:function(){return o},setClearColor:function(y,E=1){o.set(y),a=E,m(o,a)},getClearAlpha:function(){return a},setClearAlpha:function(y){a=y,m(o,a)},render:g,addToRenderList:x,dispose:p}}function my(i,e){let t=i.getParameter(i.MAX_VERTEX_ATTRIBS),n={},s=u(null),r=s,o=!1;function a(U,F,O,C,k){let X=!1,H=d(U,C,O,F);r!==H&&(r=H,c(r.object)),X=f(U,C,O,k),X&&g(U,C,O,k),k!==null&&e.update(k,i.ELEMENT_ARRAY_BUFFER),(X||o)&&(o=!1,_(U,F,O,C),k!==null&&i.bindBuffer(i.ELEMENT_ARRAY_BUFFER,e.get(k).buffer))}function l(){return i.createVertexArray()}function c(U){return i.bindVertexArray(U)}function h(U){return i.deleteVertexArray(U)}function d(U,F,O,C){let k=C.wireframe===!0,X=n[F.id];X===void 0&&(X={},n[F.id]=X);let H=U.isInstancedMesh===!0?U.id:0,te=X[H];te===void 0&&(te={},X[H]=te);let q=te[O.id];q===void 0&&(q={},te[O.id]=q);let J=q[k];return J===void 0&&(J=u(l()),q[k]=J),J}function u(U){let F=[],O=[],C=[];for(let k=0;k<t;k++)F[k]=0,O[k]=0,C[k]=0;return{geometry:null,program:null,wireframe:!1,newAttributes:F,enabledAttributes:O,attributeDivisors:C,object:U,attributes:{},index:null}}function f(U,F,O,C){let k=r.attributes,X=F.attributes,H=0,te=O.getAttributes();for(let q in te)if(te[q].location>=0){let ie=k[q],Se=X[q];if(Se===void 0&&(q==="instanceMatrix"&&U.instanceMatrix&&(Se=U.instanceMatrix),q==="instanceColor"&&U.instanceColor&&(Se=U.instanceColor)),ie===void 0||ie.attribute!==Se||Se&&ie.data!==Se.data)return!0;H++}return r.attributesNum!==H||r.index!==C}function g(U,F,O,C){let k={},X=F.attributes,H=0,te=O.getAttributes();for(let q in te)if(te[q].location>=0){let ie=X[q];ie===void 0&&(q==="instanceMatrix"&&U.instanceMatrix&&(ie=U.instanceMatrix),q==="instanceColor"&&U.instanceColor&&(ie=U.instanceColor));let Se={};Se.attribute=ie,ie&&ie.data&&(Se.data=ie.data),k[q]=Se,H++}r.attributes=k,r.attributesNum=H,r.index=C}function x(){let U=r.newAttributes;for(let F=0,O=U.length;F<O;F++)U[F]=0}function m(U){p(U,0)}function p(U,F){let O=r.newAttributes,C=r.enabledAttributes,k=r.attributeDivisors;O[U]=1,C[U]===0&&(i.enableVertexAttribArray(U),C[U]=1),k[U]!==F&&(i.vertexAttribDivisor(U,F),k[U]=F)}function y(){let U=r.newAttributes,F=r.enabledAttributes;for(let O=0,C=F.length;O<C;O++)F[O]!==U[O]&&(i.disableVertexAttribArray(O),F[O]=0)}function E(U,F,O,C,k,X,H){H===!0?i.vertexAttribIPointer(U,F,O,k,X):i.vertexAttribPointer(U,F,O,C,k,X)}function _(U,F,O,C){x();let k=C.attributes,X=O.getAttributes(),H=F.defaultAttributeValues;for(let te in X){let q=X[te];if(q.location>=0){let J=k[te];if(J===void 0&&(te==="instanceMatrix"&&U.instanceMatrix&&(J=U.instanceMatrix),te==="instanceColor"&&U.instanceColor&&(J=U.instanceColor)),J!==void 0){let ie=J.normalized,Se=J.itemSize,Re=e.get(J);if(Re===void 0)continue;let Z=Re.buffer,ae=Re.type,xe=Re.bytesPerElement,ye=ae===i.INT||ae===i.UNSIGNED_INT||J.gpuType===ga;if(J.isInterleavedBufferAttribute){let se=J.data,we=se.isInterleavedBuffer===!0?se.stride:se.itemSize,ke=J.offset;if(se.isInstancedInterleavedBuffer||se.isInstancedBufferAttribute){for(let De=0;De<q.locationSize;De++)p(q.location+De,se.meshPerAttribute);U.isInstancedMesh!==!0&&C._maxInstanceCount===void 0&&(C._maxInstanceCount=se.meshPerAttribute*se.count)}else for(let De=0;De<q.locationSize;De++)m(q.location+De);i.bindBuffer(i.ARRAY_BUFFER,Z);for(let De=0;De<q.locationSize;De++)E(q.location+De,Se/q.locationSize,ae,ie,we*xe,(ke+Se/q.locationSize*De)*xe,ye)}else{if(J.isInstancedBufferAttribute){for(let se=0;se<q.locationSize;se++)p(q.location+se,J.meshPerAttribute);U.isInstancedMesh!==!0&&C._maxInstanceCount===void 0&&(C._maxInstanceCount=J.meshPerAttribute*J.count)}else for(let se=0;se<q.locationSize;se++)m(q.location+se);i.bindBuffer(i.ARRAY_BUFFER,Z);for(let se=0;se<q.locationSize;se++)E(q.location+se,Se/q.locationSize,ae,ie,Se*xe,Se/q.locationSize*se*xe,ye)}}else if(H!==void 0){let ie=H[te];if(ie!==void 0)switch(ie.length){case 2:i.vertexAttrib2fv(q.location,ie);break;case 3:i.vertexAttrib3fv(q.location,ie);break;case 4:i.vertexAttrib4fv(q.location,ie);break;default:i.vertexAttrib1fv(q.location,ie)}}}}y()}function T(){I();for(let U in n){let F=n[U];for(let O in F){let C=F[O];for(let k in C){let X=C[k];for(let H in X)h(X[H].object),delete X[H];delete C[k]}}delete n[U]}}function w(U){if(n[U.id]===void 0)return;let F=n[U.id];for(let O in F){let C=F[O];for(let k in C){let X=C[k];for(let H in X)h(X[H].object),delete X[H];delete C[k]}}delete n[U.id]}function v(U){for(let F in n){let O=n[F];for(let C in O){let k=O[C];if(k[U.id]===void 0)continue;let X=k[U.id];for(let H in X)h(X[H].object),delete X[H];delete k[U.id]}}}function S(U){for(let F in n){let O=n[F],C=U.isInstancedMesh===!0?U.id:0,k=O[C];if(k!==void 0){for(let X in k){let H=k[X];for(let te in H)h(H[te].object),delete H[te];delete k[X]}delete O[C],Object.keys(O).length===0&&delete n[F]}}}function I(){R(),o=!0,r!==s&&(r=s,c(r.object))}function R(){s.geometry=null,s.program=null,s.wireframe=!1}return{setup:a,reset:I,resetDefaultState:R,dispose:T,releaseStatesOfGeometry:w,releaseStatesOfObject:S,releaseStatesOfProgram:v,initAttributes:x,enableAttribute:m,disableUnusedAttributes:y}}function gy(i,e,t){let n;function s(l){n=l}function r(l,c){i.drawArrays(n,l,c),t.update(c,n,1)}function o(l,c,h){h!==0&&(i.drawArraysInstanced(n,l,c,h),t.update(c,n,h))}function a(l,c,h){if(h===0)return;e.get("WEBGL_multi_draw").multiDrawArraysWEBGL(n,l,0,c,0,h);let u=0;for(let f=0;f<h;f++)u+=c[f];t.update(u,n,1)}this.setMode=s,this.render=r,this.renderInstances=o,this.renderMultiDraw=a}function vy(i,e,t,n){let s;function r(){if(s!==void 0)return s;if(e.has("EXT_texture_filter_anisotropic")===!0){let v=e.get("EXT_texture_filter_anisotropic");s=i.getParameter(v.MAX_TEXTURE_MAX_ANISOTROPY_EXT)}else s=0;return s}function o(v){return!(v!==Ci&&n.convert(v)!==i.getParameter(i.IMPLEMENTATION_COLOR_READ_FORMAT))}function a(v){let S=v===Ut&&(e.has("EXT_color_buffer_half_float")||e.has("EXT_color_buffer_float"));return!(v!==ii&&v!==Wi&&!S&&n.convert(v)!==i.getParameter(i.IMPLEMENTATION_COLOR_READ_TYPE))}function l(v){if(v==="highp"){if(i.getShaderPrecisionFormat(i.VERTEX_SHADER,i.HIGH_FLOAT).precision>0&&i.getShaderPrecisionFormat(i.FRAGMENT_SHADER,i.HIGH_FLOAT).precision>0)return"highp";v="mediump"}return v==="mediump"&&i.getShaderPrecisionFormat(i.VERTEX_SHADER,i.MEDIUM_FLOAT).precision>0&&i.getShaderPrecisionFormat(i.FRAGMENT_SHADER,i.MEDIUM_FLOAT).precision>0?"mediump":"lowp"}let c=t.precision!==void 0?t.precision:"highp",h=l(c);h!==c&&(Ue("WebGLRenderer:",c,"not supported, using",h,"instead."),c=h);let d=t.reversedDepthBuffer===!0&&e.has("EXT_clip_control"),u=t.logarithmicDepthBuffer===!0&&d===!1;t.reversedDepthBuffer===!0&&d===!1&&Ue("WebGLRenderer: Unable to use reversed depth buffer due to missing EXT_clip_control extension. Fallback to default depth buffer."),t.logarithmicDepthBuffer===!0&&d===!0&&Ue("WebGLRenderer: Logarithmic depth buffer is ignored when reversed depth buffer is enabled.");let f=i.getParameter(i.MAX_TEXTURE_IMAGE_UNITS),g=i.getParameter(i.MAX_VERTEX_TEXTURE_IMAGE_UNITS),x=i.getParameter(i.MAX_TEXTURE_SIZE),m=i.getParameter(i.MAX_CUBE_MAP_TEXTURE_SIZE),p=i.getParameter(i.MAX_VERTEX_ATTRIBS),y=i.getParameter(i.MAX_VERTEX_UNIFORM_VECTORS),E=i.getParameter(i.MAX_VARYING_VECTORS),_=i.getParameter(i.MAX_FRAGMENT_UNIFORM_VECTORS),T=i.getParameter(i.MAX_SAMPLES),w=i.getParameter(i.SAMPLES);return{isWebGL2:!0,getMaxAnisotropy:r,getMaxPrecision:l,textureFormatReadable:o,textureTypeReadable:a,precision:c,logarithmicDepthBuffer:u,reversedDepthBuffer:d,maxTextures:f,maxVertexTextures:g,maxTextureSize:x,maxCubemapSize:m,maxAttributes:p,maxVertexUniforms:y,maxVaryings:E,maxFragmentUniforms:_,maxSamples:T,samples:w}}function xy(i){let e=this,t=null,n=0,s=!1,r=!1,o=new hi,a=new ze,l={value:null,needsUpdate:!1};this.uniform=l,this.numPlanes=0,this.numIntersection=0,this.init=function(d,u){let f=d.length!==0||u||n!==0||s;return s=u,n=d.length,f},this.beginShadows=function(){r=!0,h(null)},this.endShadows=function(){r=!1},this.setGlobalState=function(d,u){t=h(d,u,0)},this.setState=function(d,u,f){let g=d.clippingPlanes,x=d.clipIntersection,m=d.clipShadows,p=i.get(d);if(!s||g===null||g.length===0||r&&!m)r?h(null):c();else{let y=r?0:n,E=y*4,_=p.clippingState||null;l.value=_,_=h(g,u,E,f);for(let T=0;T!==E;++T)_[T]=t[T];p.clippingState=_,this.numIntersection=x?this.numPlanes:0,this.numPlanes+=y}};function c(){l.value!==t&&(l.value=t,l.needsUpdate=n>0),e.numPlanes=n,e.numIntersection=0}function h(d,u,f,g){let x=d!==null?d.length:0,m=null;if(x!==0){if(m=l.value,g!==!0||m===null){let p=f+x*4,y=u.matrixWorldInverse;a.getNormalMatrix(y),(m===null||m.length<p)&&(m=new Float32Array(p));for(let E=0,_=f;E!==x;++E,_+=4)o.copy(d[E]).applyMatrix4(y,a),o.normal.toArray(m,_),m[_+3]=o.constant}l.value=m,l.needsUpdate=!0}return e.numPlanes=x,e.numIntersection=0,m}}var eo=class extends wt{constructor(e=1,t={}){super(e,e,t),this.isWebGLCubeRenderTarget=!0;let n={width:e,height:e,depth:1},s=[n,n,n,n,n,n];this.texture=new br(s),this._setTextureOptions(t),this.texture.isRenderTargetTexture=!0}fromEquirectangularTexture(e,t){this.texture.type=t.type,this.texture.colorSpace=t.colorSpace,this.texture.generateMipmaps=t.generateMipmaps,this.texture.minFilter=t.minFilter,this.texture.magFilter=t.magFilter;let n={uniforms:{tEquirect:{value:null}},vertexShader:`

				varying vec3 vWorldDirection;

				vec3 transformDirection( in vec3 dir, in mat4 matrix ) {

					return normalize( ( matrix * vec4( dir, 0.0 ) ).xyz );

				}

				void main() {

					vWorldDirection = transformDirection( position, modelMatrix );

					#include <begin_vertex>
					#include <project_vertex>

				}
			`,fragmentShader:`

				uniform sampler2D tEquirect;

				varying vec3 vWorldDirection;

				#include <common>

				void main() {

					vec3 direction = normalize( vWorldDirection );

					vec2 sampleUV = equirectUv( direction );

					gl_FragColor = texture2D( tEquirect, sampleUV );

				}
			`},s=new Nn(5,5,5),r=new ve({name:"CubemapFromEquirect",uniforms:ds(n.uniforms),vertexShader:n.vertexShader,fragmentShader:n.fragmentShader,side:Zt,blending:mn});r.uniforms.tEquirect.value=t;let o=new Xe(s,r),a=t.minFilter;return t.minFilter===di&&(t.minFilter=_t),new Xs(1,10,this).update(e,o),t.minFilter=a,o.geometry.dispose(),o.material.dispose(),this}clear(e,t=!0,n=!0,s=!0){let r=e.getRenderTarget();for(let o=0;o<6;o++)e.setRenderTarget(this,o),e.clear(t,n,s);e.setRenderTarget(r)}},ud=256,yy=3,_y=20,Ud=256,Nd=16,My=3,Sy=new P,by=new L,il=class i{constructor(e){this._renderer=e,this._cubeSize=0,this._sourceTarget=null,this._cubeCamera=new Xs(1,10,null),this._boxMesh=new Xe(new Nn(5,5,5),null),this._cubemapMaterial=null,this._equirectMaterial=null,this._blurMaterial=null,this._ggxMaterial=null,this._integrationMaterial=null}fromScene(e,t=0,n=.1,s=100,r={}){let{size:o=256,position:a=Sy}=r,l=this._renderer;this._setSize(o);let c=this._allocateTarget(),h=this._getSourceTarget(!0);t>0&&(h.texture.mipmapsAutoUpdate=!1);let d=l.autoClear,u=l.autoClearColor,f=l.autoClearDepth,g=l.autoClearStencil,x=e.background;l.autoClear=!0,l.autoClearColor=!0,l.autoClearDepth=!0,l.autoClearStencil=!0,x===null&&(e.background=l.getClearColor(by));let m=new Xs(n,s,h);return m.position.copy(a),m.update(l,e),l.autoClear=d,l.autoClearColor=u,l.autoClearDepth=f,l.autoClearStencil=g,e.background=x,t>0&&(h.texture.mipmapsAutoUpdate=!0,this._blur(c,t)),this._applyPMREM(c),c}fromEquirectangular(e,t=null){return this._fromTexture(e,t)}fromCubemap(e,t=null){return this._fromTexture(e,t)}compileCubemapShader(){this._cubemapMaterial===null&&(this._cubemapMaterial=pd(),this._compileMaterial(this._cubemapMaterial))}compileEquirectangularShader(){this._equirectMaterial===null&&(this._equirectMaterial=fd(),this._compileMaterial(this._equirectMaterial))}dispose(){this._sourceTarget!==null&&this._sourceTarget.dispose(),this._cubemapMaterial!==null&&this._cubemapMaterial.dispose(),this._equirectMaterial!==null&&this._equirectMaterial.dispose(),this._blurMaterial!==null&&this._blurMaterial.dispose(),this._ggxMaterial!==null&&this._ggxMaterial.dispose(),this._integrationMaterial!==null&&this._integrationMaterial.dispose(),this._boxMesh.geometry.dispose()}static lodToRoughness(e,t){return t>0?1-Math.sqrt(1-e/t):0}_setSize(e){this._cubeSize=Math.max(ud,Sc(e))}_fromTexture(e,t){e.mapping===cs||e.mapping===Ks?this._setSize(e.image.length===0?ud:e.image[0].width||e.image[0].image.width):this._setSize(e.image.width/4);let n=t||this._allocateTarget();return this._textureToCubemap(e),this._applyPMREM(n),n}_allocateTarget(){let e=this._cubeSize,t=dd(e,!1,!1),n=Math.log2(e)-yy;for(let s=0;s<=n;s++)t.texture.mipmaps.push({width:e>>s,height:e>>s});return t.texture.name="PMREM",t.texture.isPMREMTexture=!0,t}_getSourceTarget(e=!1){let t=this._cubeSize,n=this._sourceTarget;return(n===null||n.width!==t||e&&n.depthBuffer===!1)&&(n!==null&&n.dispose(),this._sourceTarget=dd(t,!0,e)),this._sourceTarget}_compileMaterial(e){this._boxMesh.material=e,this._renderer.compile(this._boxMesh,this._cubeCamera.children[0])}_renderCube(e,t,n){let s=this._boxMesh,r=this._cubeCamera;s.material=n,r.renderTarget=e,r.activeMipmapLevel=t;let o=e.width>>t;e.viewport.set(0,0,o,o),r.update(this._renderer,s),e.viewport.set(0,0,e.width,e.height)}_textureToCubemap(e){let t;e.mapping===cs||e.mapping===Ks?(this._cubemapMaterial===null&&(this._cubemapMaterial=pd()),t=this._cubemapMaterial,t.uniforms.flipEnvMap.value=e.isRenderTargetTexture===!1?-1:1):(this._equirectMaterial===null&&(this._equirectMaterial=fd()),t=this._equirectMaterial),t.uniforms.envMap.value=e,this._renderCube(this._getSourceTarget(),0,t)}_applyPMREM(e){this._ggxMaterial===null&&(this._ggxMaterial=wy(),this._integrationMaterial=Ty());let t=this._cubeSize,n=e.texture.mipmaps.length-1,s=this._ggxMaterial.uniforms;s.envMap.value=this._sourceTarget.texture;let r=this._integrationMaterial.uniforms;r.envMap.value=this._sourceTarget.texture,r.sourceLod.value=Math.log2(t/Nd);for(let o=0;o<=n;o++){let a=i.lodToRoughness(o,n);if(o>n-My)r.roughness.value=a,this._renderCube(e,o,this._integrationMaterial);else{let l=a>0?Math.log2(t)+.5*Math.log2(6/(Ud*Math.pow(a,4)))+.5:0;s.roughness.value=a,s.lodBias.value=l,this._renderCube(e,o,this._ggxMaterial)}}}_blur(e,t){this._blurMaterial===null&&(this._blurMaterial=Ey());let n=this._blurMaterial,s=n.uniforms,r=this._sourceTarget;s.sigma.value=Math.min(t,Math.PI)/Math.SQRT2,s.envMap.value=r.texture,this._renderCube(e,0,n),s.envMap.value=e.texture,this._renderCube(r,0,n)}};function dd(i,e,t){return new eo(i,{minFilter:di,generateMipmaps:e,type:Ut,colorSpace:gr,depthBuffer:t})}function to(i,e,t){return new ve({name:i,uniforms:e,vertexShader:We.cube_vert,fragmentShader:t,side:Zt,blending:mn,depthTest:!1,depthWrite:!1})}function wy(){return to("PMREMGGXConvolution",{envMap:{value:null},roughness:{value:0},lodBias:{value:0}},`

		#define GGX_SAMPLES ${Ud}u

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float roughness;
		uniform float lodBias;

		#include <common>

		// Van der Corput radical inverse
		float radicalInverse_VdC( uint bits ) {

			bits = ( bits << 16u ) | ( bits >> 16u );
			bits = ( ( bits & 0x55555555u ) << 1u ) | ( ( bits & 0xAAAAAAAAu ) >> 1u );
			bits = ( ( bits & 0x33333333u ) << 2u ) | ( ( bits & 0xCCCCCCCCu ) >> 2u );
			bits = ( ( bits & 0x0F0F0F0Fu ) << 4u ) | ( ( bits & 0xF0F0F0F0u ) >> 4u );
			bits = ( ( bits & 0x00FF00FFu ) << 8u ) | ( ( bits & 0xFF00FF00u ) >> 8u );
			return float( bits ) * 2.3283064365386963e-10; // / 0x100000000

		}

		// Hammersley sequence
		vec2 hammersley( uint i, uint N ) {

			return vec2( float( i ) / float( N ), radicalInverse_VdC( i ) );

		}

		void main() {

			vec3 N = normalize( vWorldDirection );

			// For very low roughness, just sample the environment directly
			if ( roughness < 0.001 ) {

				gl_FragColor = vec4( textureLod( envMap, N, 0.0 ).rgb, 1.0 );
				return;

			}

			float alpha = roughness * roughness;
			float alpha2 = alpha * alpha;

			// Tangent space basis for VNDF sampling
			vec3 up = abs( N.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
			vec3 tangent = normalize( cross( up, N ) );
			vec3 bitangent = cross( N, tangent );

			vec3 prefilteredColor = vec3( 0.0 );
			float totalWeight = 0.0;

			for ( uint i = 0u; i < GGX_SAMPLES; i ++ ) {

				vec2 Xi = hammersley( i, GGX_SAMPLES );

				// With V = N, sample the reflected direction directly.
				float invQ = 1.0 / ( 1.0 - Xi.x + alpha2 * Xi.x );
				float NdotL = ( 1.0 - Xi.x - alpha2 * Xi.x ) * invQ;

				if ( NdotL > 0.0 ) {

					float phi = 2.0 * PI * Xi.y;
					float sinTheta = 2.0 * alpha * sqrt( Xi.x * ( 1.0 - Xi.x ) ) * invQ;
					vec3 L = N * NdotL + ( tangent * cos( phi ) + bitangent * sin( phi ) ) * sinTheta;

					// Match the source mip to the sample's solid angle. The terms
					// independent of the sample are precomputed in lodBias.
					float d = alpha2 * invQ;
					float lod = max( log2( d ) + lodBias, 0.0 );

					// Weight by NdotL for the split-sum approximation
					prefilteredColor += textureLod( envMap, L, lod ).rgb * NdotL;
					totalWeight += NdotL;

				}

			}

			gl_FragColor = vec4( prefilteredColor / totalWeight, 1.0 );

		}
	`)}function Ty(){return to("PMREMGGXIntegration",{envMap:{value:null},roughness:{value:0},sourceLod:{value:0},sourceSize:{value:Nd}},`

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float roughness;
		uniform float sourceLod;
		uniform int sourceSize;

		void main() {

			vec3 N = normalize( vWorldDirection );

			float alpha = roughness * roughness;
			float alpha2 = alpha * alpha;

			float texelSize = 2.0 / float( sourceSize );

			vec3 prefilteredColor = vec3( 0.0 );
			float totalWeight = 0.0;

			// Pair opposite texels: only the one in N's hemisphere contributes.
			for ( int face = 0; face < 3; face ++ ) {

				for ( int y = 0; y < sourceSize; y ++ ) {

					for ( int x = 0; x < sourceSize; x ++ ) {

						vec2 uv = ( vec2( x, y ) + 0.5 ) * texelSize - 1.0;
						vec3 texelDirection = face == 0 ? vec3( 1.0, uv ) : ( face == 1 ? vec3( uv.x, 1.0, uv.y ) : vec3( uv, 1.0 ) );

						float invDistance = inversesqrt( 1.0 + dot( uv, uv ) );
						float NdotL = dot( N, texelDirection );
						texelDirection *= NdotL < 0.0 ? - 1.0 : 1.0;
						NdotL = abs( NdotL ) * invDistance;

						// With V = N, NdotH squared is ( 1 + NdotL ) / 2. Common factors
						// in the GGX distribution and texel solid angle cancel when normalized.
						float d = 1.0 + alpha2 + ( alpha2 - 1.0 ) * NdotL;
						float weight = NdotL * invDistance * invDistance * invDistance / ( d * d );

						prefilteredColor += textureLod( envMap, texelDirection, sourceLod ).rgb * weight;
						totalWeight += weight;

					}

				}

			}

			gl_FragColor = vec4( prefilteredColor / totalWeight, 1.0 );

		}
	`)}function Ey(){return to("PMREMSphericalGaussianBlur",{envMap:{value:null},sigma:{value:0}},`

		#define SAMPLES ${_y}
		#define GOLDEN_ANGLE 2.39996322973

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float sigma;

		#include <common>

		void main() {

			vec3 outputDirection = normalize( vWorldDirection );

			vec3 up = abs( outputDirection.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
			vec3 tangent = normalize( cross( up, outputDirection ) );
			vec3 bitangent = cross( outputDirection, tangent );

			// Truncate the kernel at three standard deviations or at the antipode.
			float thetaMax = min( 3.0 * sigma, PI );
			float truncation = 1.0 - exp( - 0.5 * thetaMax * thetaMax / ( sigma * sigma ) );

			vec3 accumColor = vec3( 0.0 );
			float accumWeight = 0.0;

			for ( int i = 0; i < SAMPLES; i ++ ) {

				// Stratified inverse-CDF sampling of the Gaussian, placed on a golden-angle spiral.
				float stratum = ( float( i ) + 0.5 ) / float( SAMPLES );
				float theta = sigma * sqrt( - 2.0 * log( 1.0 - stratum * truncation ) );
				float phi = float( i ) * GOLDEN_ANGLE;

				vec3 offset = cos( phi ) * tangent + sin( phi ) * bitangent;
				vec3 sampleDirection = cos( theta ) * outputDirection + sin( theta ) * offset;

				// Correct the planar sample density to solid angle.
				float weight = sin( theta ) / theta;

				accumColor += weight * textureLod( envMap, sampleDirection, 0.0 ).rgb;
				accumWeight += weight;

			}

			gl_FragColor = vec4( accumColor / accumWeight, 1.0 );

		}
	`)}function fd(){return to("PMREMEquirectangularToCubemap",{envMap:{value:null}},`

		varying vec3 vWorldDirection;

		uniform sampler2D envMap;

		#include <common>

		void main() {

			// Average four subpixel samples to preserve small, bright features.
			vec3 direction = normalize( vWorldDirection );
			vec3 dx = dFdx( direction ) * 0.25;
			vec3 dy = dFdy( direction ) * 0.25;

			vec3 color = textureLod( envMap, equirectUv( normalize( direction - dx - dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction + dx - dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction - dx + dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction + dx + dy ) ), 0.0 ).rgb;
			gl_FragColor = vec4( color * 0.25, 1.0 );

		}
	`)}function pd(){return to("PMREMCubemapToCubemap",{envMap:{value:null},flipEnvMap:{value:-1}},`

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float flipEnvMap;

		void main() {

			gl_FragColor = vec4( textureCube( envMap, vec3( flipEnvMap * vWorldDirection.x, vWorldDirection.yz ) ).rgb, 1.0 );

		}
	`)}function Ay(i){let e=new WeakMap,t=new WeakMap,n=null;function s(u,f=!1){return u==null?null:f?o(u):r(u)}function r(u){if(u&&u.isTexture){let f=u.mapping;if(f===fa||f===pa)if(e.has(u)){let g=e.get(u).texture;return a(g,u.mapping)}else{let g=u.image;if(g&&g.height>0){let x=new eo(g.height);return x.fromEquirectangularTexture(i,u),e.set(u,x),u.addEventListener("dispose",c),a(x.texture,u.mapping)}else return null}}return u}function o(u){if(u&&u.isTexture&&u.isPMREMTexture!==!0){let f=u.mapping,g=f===fa||f===pa,x=f===cs||f===Ks;if(g||x){let m=t.get(u),p=m!==void 0?m.texture.pmremVersion:0;if(u.isRenderTargetTexture&&u.pmremVersion!==p)return n===null&&(n=new il(i)),m=g?n.fromEquirectangular(u,m):n.fromCubemap(u,m),m.texture.pmremVersion=u.pmremVersion,t.set(u,m),m.texture;if(m!==void 0)return m.texture;{let y=u.image;return g&&y&&y.height>0||x&&y&&l(y)?(n===null&&(n=new il(i)),m=g?n.fromEquirectangular(u):n.fromCubemap(u),m.texture.pmremVersion=u.pmremVersion,t.set(u,m),u.addEventListener("dispose",h),m.texture):null}}}return u}function a(u,f){return f===fa?u.mapping=cs:f===pa&&(u.mapping=Ks),u}function l(u){let f=0,g=6;for(let x=0;x<g;x++)u[x]!==void 0&&f++;return f===g}function c(u){let f=u.target;f.removeEventListener("dispose",c);let g=e.get(f);g!==void 0&&(e.delete(f),g.dispose())}function h(u){let f=u.target;f.removeEventListener("dispose",h);let g=t.get(f);g!==void 0&&(t.delete(f),g.dispose())}function d(){e=new WeakMap,t=new WeakMap,n!==null&&(n.dispose(),n=null)}return{get:s,dispose:d}}function Cy(i){let e={};function t(n){if(e[n]!==void 0)return e[n];let s=i.getExtension(n);return e[n]=s,s}return{has:function(n){return t(n)!==null},init:function(){t("EXT_color_buffer_float"),t("WEBGL_clip_cull_distance"),t("OES_texture_float_linear"),t("EXT_color_buffer_half_float"),t("WEBGL_multisampled_render_to_texture"),t("WEBGL_render_shared_exponent")},get:function(n){let s=t(n);return s===null&&pr("WebGLRenderer: "+n+" extension not supported."),s}}}function Ry(i,e,t,n){let s={},r=new WeakMap,o=new FinalizationRegistry(g=>delete s[g]);function a(g){l(g.target)}function l(g){g.index!==null&&e.remove(g.index);for(let m in g.attributes)e.remove(g.attributes[m]);g.removeEventListener("dispose",a),delete s[g.id],o.unregister(g);let x=r.get(g);x&&(e.remove(x),r.delete(g)),n.releaseStatesOfGeometry(g),g.isInstancedBufferGeometry===!0&&delete g._maxInstanceCount,t.memory.geometries--}function c(g,x){return s[x.id]!==void 0||(x.addEventListener("dispose",a),s[x.id]=new WeakRef(x),o.register(x,x.id,x),t.memory.geometries++),x}function h(g){let x=g.attributes;for(let m in x)e.update(x[m],i.ARRAY_BUFFER)}function d(g){let x=g.index,m=g.attributes.position,p=0;if(m===void 0)return;let y=x!==null?x.array.length:m.array.length/3-1,E=m.count>=65535?Mr:_r,_=new E(Math.ceil(y/3)*6,1),T=_.array;if(x!==null){let v=x.array;p=x.version;for(let S=0,I=0;S<y;S+=3){let R=v[S+0],U=v[S+1],F=v[S+2];T[I++]=R,T[I++]=U,T[I++]=U,T[I++]=F,T[I++]=F,T[I++]=R}}else{p=m.version;for(let v=0,S=0;v<y;v+=3){let I=v+0,R=v+1,U=v+2;T[S++]=I,T[S++]=R,T[S++]=R,T[S++]=U,T[S++]=U,T[S++]=I}}_.version=p;let w=r.get(g);w&&e.remove(w),r.set(g,_)}function u(g){let x=r.get(g);if(x){let m=g.index;m!==null&&x.version<m.version&&d(g)}else d(g);return r.get(g)}function f(){for(let g in s){let x=s[g].deref();x!==void 0&&l(x)}}return{get:c,update:h,getWireframeAttribute:u,dispose:f}}function Py(i,e,t){let n;function s(d){n=d}let r,o;function a(d){r=d.type,o=d.bytesPerElement}function l(d,u){i.drawElements(n,u,r,d*o),t.update(u,n,1)}function c(d,u,f){f!==0&&(i.drawElementsInstanced(n,u,r,d*o,f),t.update(u,n,f))}function h(d,u,f){if(f===0)return;e.get("WEBGL_multi_draw").multiDrawElementsWEBGL(n,u,0,r,d,0,f);let x=0;for(let m=0;m<f;m++)x+=u[m];t.update(x,n,1)}this.setMode=s,this.setIndex=a,this.render=l,this.renderInstances=c,this.renderMultiDraw=h}function Iy(i){let e={geometries:0,textures:0},t={frame:0,calls:0,triangles:0,points:0,lines:0};function n(r,o,a){switch(t.calls++,o){case i.TRIANGLES:t.triangles+=a*(r/3);break;case i.LINES:t.lines+=a*(r/2);break;case i.LINE_STRIP:t.lines+=a*(r-1);break;case i.LINE_LOOP:t.lines+=a*r;break;case i.POINTS:t.points+=a*r;break;default:Fe("WebGLInfo: Unknown draw mode:",o);break}}function s(){t.calls=0,t.triangles=0,t.points=0,t.lines=0}return{memory:e,render:t,programs:null,autoReset:!0,reset:s,update:n}}function Dy(i,e,t){let n=new WeakMap,s=new vt;function r(o,a,l){let c=o.morphTargetInfluences,h=a.morphAttributes.position||a.morphAttributes.normal||a.morphAttributes.color,d=h!==void 0?h.length:0,u=n.get(a);if(u===void 0||u.count!==d){let I=function(){v.dispose(),n.delete(a),a.removeEventListener("dispose",I)};u!==void 0&&u.texture.dispose();let f=a.morphAttributes.position!==void 0,g=a.morphAttributes.normal!==void 0,x=a.morphAttributes.color!==void 0,m=a.morphAttributes.position||[],p=a.morphAttributes.normal||[],y=a.morphAttributes.color||[],E=0;f===!0&&(E=1),g===!0&&(E=2),x===!0&&(E=3);let _=a.attributes.position.count*E,T=1;_>e.maxTextureSize&&(T=Math.ceil(_/e.maxTextureSize),_=e.maxTextureSize);let w=new Float32Array(_*T*4*d),v=new yr(w,_,T,d);v.type=Wi,v.needsUpdate=!0;let S=E*4;for(let R=0;R<d;R++){let U=m[R],F=p[R],O=y[R],C=_*T*4*R;for(let k=0;k<U.count;k++){let X=k*S;f===!0&&(s.fromBufferAttribute(U,k),w[C+X+0]=s.x,w[C+X+1]=s.y,w[C+X+2]=s.z,w[C+X+3]=0),g===!0&&(s.fromBufferAttribute(F,k),w[C+X+4]=s.x,w[C+X+5]=s.y,w[C+X+6]=s.z,w[C+X+7]=0),x===!0&&(s.fromBufferAttribute(O,k),w[C+X+8]=s.x,w[C+X+9]=s.y,w[C+X+10]=s.z,w[C+X+11]=O.itemSize===4?s.w:1)}}u={count:d,texture:v,size:new oe(_,T)},n.set(a,u),a.addEventListener("dispose",I)}if(o.isInstancedMesh===!0&&o.morphTexture!==null)l.getUniforms().setValue(i,"morphTexture",o.morphTexture,t);else{let f=0;for(let x=0;x<c.length;x++)f+=c[x];let g=a.morphTargetsRelative?1:1-f;l.getUniforms().setValue(i,"morphTargetBaseInfluence",g),l.getUniforms().setValue(i,"morphTargetInfluences",c)}l.getUniforms().setValue(i,"morphTargetsTexture",u.texture,t),l.getUniforms().setValue(i,"morphTargetsTextureSize",u.size)}return{update:r}}function Ly(i,e,t,n,s){let r=new WeakMap;function o(c){let h=s.render.frame,d=c.geometry,u=e.get(c,d);if(r.get(u)!==h&&(e.update(u),r.set(u,h)),c.isInstancedMesh&&(c.hasEventListener("dispose",l)===!1&&c.addEventListener("dispose",l),r.get(c)!==h&&(t.update(c.instanceMatrix,i.ARRAY_BUFFER),c.instanceColor!==null&&t.update(c.instanceColor,i.ARRAY_BUFFER),r.set(c,h))),c.isSkinnedMesh){let f=c.skeleton;r.get(f)!==h&&(f.update(),r.set(f,h))}return u}function a(){r=new WeakMap}function l(c){let h=c.target;h.removeEventListener("dispose",l),n.releaseStatesOfObject(h),t.remove(h.instanceMatrix),h.instanceColor!==null&&t.remove(h.instanceColor)}return{update:o,dispose:a}}var Uy={[zr]:"LINEAR_TONE_MAPPING",[Or]:"REINHARD_TONE_MAPPING",[Br]:"CINEON_TONE_MAPPING",[gn]:"ACES_FILMIC_TONE_MAPPING",[Vr]:"AGX_TONE_MAPPING",[Gr]:"NEUTRAL_TONE_MAPPING",[Hr]:"CUSTOM_TONE_MAPPING"};function Ny(i,e,t,n,s,r){let o=new wt(e,t,{type:i,depthBuffer:s,stencilBuffer:r,samples:n?4:0,storeMultisampledDepthBuffer:!1,storeMultisampledStencilBuffer:!1,resolveDepthBuffer:!1,resolveStencilBuffer:!1}),a=null,l=null,c=null,h=new ut;h.setAttribute("position",new Ke([-1,3,0,-1,-1,0,3,-1,0],3)),h.setAttribute("uv",new Ke([0,2,0,0,2,0],2));let d=new Hs({uniforms:{tDiffuse:{value:null}},vertexShader:`
			precision highp float;

			uniform mat4 modelViewMatrix;
			uniform mat4 projectionMatrix;

			attribute vec3 position;
			attribute vec2 uv;

			varying vec2 vUv;

			void main() {
				vUv = uv;
				gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
			}`,fragmentShader:`
			precision highp float;

			uniform sampler2D tDiffuse;

			varying vec2 vUv;

			#include <tonemapping_pars_fragment>
			#include <colorspace_pars_fragment>

			void main() {
				gl_FragColor = texture2D( tDiffuse, vUv );

				#ifdef LINEAR_TONE_MAPPING
					gl_FragColor.rgb = LinearToneMapping( gl_FragColor.rgb );
				#elif defined( REINHARD_TONE_MAPPING )
					gl_FragColor.rgb = ReinhardToneMapping( gl_FragColor.rgb );
				#elif defined( CINEON_TONE_MAPPING )
					gl_FragColor.rgb = CineonToneMapping( gl_FragColor.rgb );
				#elif defined( ACES_FILMIC_TONE_MAPPING )
					gl_FragColor.rgb = ACESFilmicToneMapping( gl_FragColor.rgb );
				#elif defined( AGX_TONE_MAPPING )
					gl_FragColor.rgb = AgXToneMapping( gl_FragColor.rgb );
				#elif defined( NEUTRAL_TONE_MAPPING )
					gl_FragColor.rgb = NeutralToneMapping( gl_FragColor.rgb );
				#elif defined( CUSTOM_TONE_MAPPING )
					gl_FragColor.rgb = CustomToneMapping( gl_FragColor.rgb );
				#endif

				#ifdef SRGB_TRANSFER
					gl_FragColor = sRGBTransferOETF( gl_FragColor );
				#endif
			}`,depthTest:!1,depthWrite:!1}),u=new Xe(h,d),f=new os(-1,1,1,-1,0,1),g=null,x=null,m=!1,p,y=null,E=[],_=!1;this.setSize=function(T,w){o.setSize(T,w),a!==null&&a.setSize(T,w),l!==null&&l.setSize(T,w);for(let v=0;v<E.length;v++){let S=E[v];S.setSize&&S.setSize(T,w)}},this.setEffects=function(T){E=T,_=E.length>0&&E[0].isRenderPass===!0;let w=o.width,v=o.height;E.length>0&&a===null&&(a=new wt(w,v,{type:Ut,depthBuffer:!1,stencilBuffer:!1}),l=new wt(w,v,{type:Ut,depthBuffer:!1,stencilBuffer:!1}));let S=s===!0&&E.some(I=>I.needsDepthTexture===!0);S!==(o.depthTexture!==null)&&(S===!0&&c===null&&(c=new pn(w,v),r===!0&&(c.format=vn,c.type=us)),o.dispose(),o.depthTexture=S?c:null,o.resolveDepthBuffer=S,o.storeMultisampledDepthBuffer=S);for(let I=0;I<E.length;I++){let R=E[I];R.setSize&&R.setSize(w,v),S&&R.needsDepthTexture===!0&&R.setDepthTexture&&R.setDepthTexture(c)}},this.begin=function(T,w){if(m||T.toneMapping===Ni&&E.length===0)return!1;if(y=w,w!==null){let v=w.width,S=w.height;(o.width!==v||o.height!==S)&&this.setSize(v,S)}return _===!1&&T.setRenderTarget(o),p=T.toneMapping,T.toneMapping=Ni,!0},this.hasRenderPass=function(){return _},this.end=function(T,w){T.toneMapping=p,m=!0;let v=o,S=a;for(let I=0;I<E.length;I++){let R=E[I];R.enabled!==!1&&(R.render(T,S,v,w),R.needsSwap!==!1&&(v=S,S=S===a?l:a))}if(g!==T.outputColorSpace||x!==T.toneMapping){g=T.outputColorSpace,x=T.toneMapping,d.defines={},Ye.getTransfer(g)===st&&(d.defines.SRGB_TRANSFER="");let I=Uy[x];I&&(d.defines[I]=""),d.needsUpdate=!0}d.uniforms.tDiffuse.value=v.texture,T.setRenderTarget(y),T.render(u,f),y=null,m=!1},this.isCompositing=function(){return m},this.dispose=function(){o.dispose(),a!==null&&a.dispose(),l!==null&&l.dispose(),h.dispose(),d.dispose()}}var Fd=new Gt,kd=new pn(1,1),zd=new wr(1),Od=new yr,Bd=new qo,Hd=new br,md=[],gd=[],vd=new Float32Array(16),xd=new Float32Array(9),yd=new Float32Array(4);function er(i,e,t){let n=i[0];if(n<=0||n>0)return i;let s=e*t,r=md[s];if(r===void 0&&(r=new Float32Array(s),md[s]=r),e!==0){n.toArray(r,0);for(let o=1,a=0;o!==e;++o)a+=t,i[o].toArray(r,a)}return r}function Nt(i,e){if(i.length!==e.length)return!1;for(let t=0,n=i.length;t<n;t++)if(i[t]!==e[t])return!1;return!0}function Ft(i,e){for(let t=0,n=e.length;t<n;t++)i[t]=e[t]}function sl(i,e){let t=gd[e];t===void 0&&(t=new Int32Array(e),gd[e]=t);for(let n=0;n!==e;++n)t[n]=i.allocateTextureUnit();return t}function Fy(i,e){let t=this.cache;t[0]!==e&&(i.uniform1f(this.addr,e),t[0]=e)}function ky(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y)&&(i.uniform2f(this.addr,e.x,e.y),t[0]=e.x,t[1]=e.y);else{if(Nt(t,e))return;i.uniform2fv(this.addr,e),Ft(t,e)}}function zy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y||t[2]!==e.z)&&(i.uniform3f(this.addr,e.x,e.y,e.z),t[0]=e.x,t[1]=e.y,t[2]=e.z);else if(e.r!==void 0)(t[0]!==e.r||t[1]!==e.g||t[2]!==e.b)&&(i.uniform3f(this.addr,e.r,e.g,e.b),t[0]=e.r,t[1]=e.g,t[2]=e.b);else{if(Nt(t,e))return;i.uniform3fv(this.addr,e),Ft(t,e)}}function Oy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y||t[2]!==e.z||t[3]!==e.w)&&(i.uniform4f(this.addr,e.x,e.y,e.z,e.w),t[0]=e.x,t[1]=e.y,t[2]=e.z,t[3]=e.w);else{if(Nt(t,e))return;i.uniform4fv(this.addr,e),Ft(t,e)}}function By(i,e){let t=this.cache,n=e.elements;if(n===void 0){if(Nt(t,e))return;i.uniformMatrix2fv(this.addr,!1,e),Ft(t,e)}else{if(Nt(t,n))return;yd.set(n),i.uniformMatrix2fv(this.addr,!1,yd),Ft(t,n)}}function Hy(i,e){let t=this.cache,n=e.elements;if(n===void 0){if(Nt(t,e))return;i.uniformMatrix3fv(this.addr,!1,e),Ft(t,e)}else{if(Nt(t,n))return;xd.set(n),i.uniformMatrix3fv(this.addr,!1,xd),Ft(t,n)}}function Vy(i,e){let t=this.cache,n=e.elements;if(n===void 0){if(Nt(t,e))return;i.uniformMatrix4fv(this.addr,!1,e),Ft(t,e)}else{if(Nt(t,n))return;vd.set(n),i.uniformMatrix4fv(this.addr,!1,vd),Ft(t,n)}}function Gy(i,e){let t=this.cache;t[0]!==e&&(i.uniform1i(this.addr,e),t[0]=e)}function Wy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y)&&(i.uniform2i(this.addr,e.x,e.y),t[0]=e.x,t[1]=e.y);else{if(Nt(t,e))return;i.uniform2iv(this.addr,e),Ft(t,e)}}function Xy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y||t[2]!==e.z)&&(i.uniform3i(this.addr,e.x,e.y,e.z),t[0]=e.x,t[1]=e.y,t[2]=e.z);else{if(Nt(t,e))return;i.uniform3iv(this.addr,e),Ft(t,e)}}function qy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y||t[2]!==e.z||t[3]!==e.w)&&(i.uniform4i(this.addr,e.x,e.y,e.z,e.w),t[0]=e.x,t[1]=e.y,t[2]=e.z,t[3]=e.w);else{if(Nt(t,e))return;i.uniform4iv(this.addr,e),Ft(t,e)}}function Yy(i,e){let t=this.cache;t[0]!==e&&(i.uniform1ui(this.addr,e),t[0]=e)}function Zy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y)&&(i.uniform2ui(this.addr,e.x,e.y),t[0]=e.x,t[1]=e.y);else{if(Nt(t,e))return;i.uniform2uiv(this.addr,e),Ft(t,e)}}function Ky(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y||t[2]!==e.z)&&(i.uniform3ui(this.addr,e.x,e.y,e.z),t[0]=e.x,t[1]=e.y,t[2]=e.z);else{if(Nt(t,e))return;i.uniform3uiv(this.addr,e),Ft(t,e)}}function jy(i,e){let t=this.cache;if(e.x!==void 0)(t[0]!==e.x||t[1]!==e.y||t[2]!==e.z||t[3]!==e.w)&&(i.uniform4ui(this.addr,e.x,e.y,e.z,e.w),t[0]=e.x,t[1]=e.y,t[2]=e.z,t[3]=e.w);else{if(Nt(t,e))return;i.uniform4uiv(this.addr,e),Ft(t,e)}}function rl(i){return i.version===0&&(i.compareFunction=xc,i.needsUpdate=!0),i}function $y(i,e,t){let n=this.cache,s=t.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s);let r;this.type===i.SAMPLER_2D_SHADOW?r=rl(kd):r=Fd,t.setTexture2D(e||r,s)}function Jy(i,e,t){let n=this.cache,s=t.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s),t.setTexture3D(e||Bd,s)}function Qy(i,e,t){let n=this.cache,s=t.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s);let r;this.type===i.SAMPLER_CUBE_SHADOW?r=rl(zd):r=Hd,t.setTextureCube(e||r,s)}function e_(i,e,t){let n=this.cache,s=t.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s),t.setTexture2DArray(e||Od,s)}function t_(i){switch(i){case 5126:return Fy;case 35664:return ky;case 35665:return zy;case 35666:return Oy;case 35674:return By;case 35675:return Hy;case 35676:return Vy;case 5124:case 35670:return Gy;case 35667:case 35671:return Wy;case 35668:case 35672:return Xy;case 35669:case 35673:return qy;case 5125:return Yy;case 36294:return Zy;case 36295:return Ky;case 36296:return jy;case 35678:case 36198:case 36298:case 36306:case 35682:return $y;case 35679:case 36299:case 36307:return Jy;case 35680:case 36300:case 36308:case 36293:return Qy;case 36289:case 36303:case 36311:case 36292:return e_}}function i_(i,e){i.uniform1fv(this.addr,e)}function n_(i,e){let t=er(e,this.size,2);i.uniform2fv(this.addr,t)}function s_(i,e){let t=er(e,this.size,3);i.uniform3fv(this.addr,t)}function r_(i,e){let t=er(e,this.size,4);i.uniform4fv(this.addr,t)}function o_(i,e){let t=er(e,this.size,4);i.uniformMatrix2fv(this.addr,!1,t)}function a_(i,e){let t=er(e,this.size,9);i.uniformMatrix3fv(this.addr,!1,t)}function l_(i,e){let t=er(e,this.size,16);i.uniformMatrix4fv(this.addr,!1,t)}function c_(i,e){i.uniform1iv(this.addr,e)}function h_(i,e){i.uniform2iv(this.addr,e)}function u_(i,e){i.uniform3iv(this.addr,e)}function d_(i,e){i.uniform4iv(this.addr,e)}function f_(i,e){i.uniform1uiv(this.addr,e)}function p_(i,e){i.uniform2uiv(this.addr,e)}function m_(i,e){i.uniform3uiv(this.addr,e)}function g_(i,e){i.uniform4uiv(this.addr,e)}function v_(i,e,t){let n=this.cache,s=e.length,r=sl(t,s);Nt(n,r)||(i.uniform1iv(this.addr,r),Ft(n,r));let o;this.type===i.SAMPLER_2D_SHADOW?o=rl(kd):o=Fd;for(let a=0;a!==s;++a)t.setTexture2D(e[a]||o,r[a])}function x_(i,e,t){let n=this.cache,s=e.length,r=sl(t,s);Nt(n,r)||(i.uniform1iv(this.addr,r),Ft(n,r));for(let o=0;o!==s;++o)t.setTexture3D(e[o]||Bd,r[o])}function y_(i,e,t){let n=this.cache,s=e.length,r=sl(t,s);Nt(n,r)||(i.uniform1iv(this.addr,r),Ft(n,r));let o;this.type===i.SAMPLER_CUBE_SHADOW?o=rl(zd):o=Hd;for(let a=0;a!==s;++a)t.setTextureCube(e[a]||o,r[a])}function __(i,e,t){let n=this.cache,s=e.length,r=sl(t,s);Nt(n,r)||(i.uniform1iv(this.addr,r),Ft(n,r));for(let o=0;o!==s;++o)t.setTexture2DArray(e[o]||Od,r[o])}function M_(i){switch(i){case 5126:return i_;case 35664:return n_;case 35665:return s_;case 35666:return r_;case 35674:return o_;case 35675:return a_;case 35676:return l_;case 5124:case 35670:return c_;case 35667:case 35671:return h_;case 35668:case 35672:return u_;case 35669:case 35673:return d_;case 5125:return f_;case 36294:return p_;case 36295:return m_;case 36296:return g_;case 35678:case 36198:case 36298:case 36306:case 35682:return v_;case 35679:case 36299:case 36307:return x_;case 35680:case 36300:case 36308:case 36293:return y_;case 36289:case 36303:case 36311:case 36292:return __}}var Pc=class{constructor(e,t,n){this.id=e,this.addr=n,this.cache=[],this.type=t.type,this.setValue=t_(t.type)}},Ic=class{constructor(e,t,n){this.id=e,this.addr=n,this.cache=[],this.type=t.type,this.size=t.size,this.setValue=M_(t.type)}},Dc=class{constructor(e){this.id=e,this.seq=[],this.map={}}setValue(e,t,n){let s=this.seq;for(let r=0,o=s.length;r!==o;++r){let a=s[r];a.setValue(e,t[a.id],n)}}},Cc=/(\w+)(\])?(\[|\.)?/g;function _d(i,e){i.seq.push(e),i.map[e.id]=e}function S_(i,e,t){let n=i.name,s=n.length;for(Cc.lastIndex=0;;){let r=Cc.exec(n),o=Cc.lastIndex,a=r[1],l=r[2]==="]",c=r[3];if(l&&(a=a|0),c===void 0||c==="["&&o+2===s){_d(t,c===void 0?new Pc(a,i,e):new Ic(a,i,e));break}else{let d=t.map[a];d===void 0&&(d=new Dc(a),_d(t,d)),t=d}}}var Qs=class{constructor(e,t){this.seq=[],this.map={};let n=e.getProgramParameter(t,e.ACTIVE_UNIFORMS);for(let o=0;o<n;++o){let a=e.getActiveUniform(t,o),l=e.getUniformLocation(t,a.name);S_(a,l,this)}let s=[],r=[];for(let o of this.seq)o.type===e.SAMPLER_2D_SHADOW||o.type===e.SAMPLER_CUBE_SHADOW||o.type===e.SAMPLER_2D_ARRAY_SHADOW?s.push(o):r.push(o);s.length>0&&(this.seq=s.concat(r))}setValue(e,t,n,s){let r=this.map[t];r!==void 0&&r.setValue(e,n,s)}setOptional(e,t,n){let s=t[n];s!==void 0&&this.setValue(e,n,s)}static upload(e,t,n,s){for(let r=0,o=t.length;r!==o;++r){let a=t[r],l=n[a.id];l.needsUpdate!==!1&&a.setValue(e,l.value,s)}}static seqWithValue(e,t){let n=[];for(let s=0,r=e.length;s!==r;++s){let o=e[s];o.id in t&&n.push(o)}return n}};function Md(i,e,t){let n=i.createShader(e);return i.shaderSource(n,t),i.compileShader(n),n}var b_=37297,w_=0;function T_(i,e){let t=i.split(`
`),n=[],s=Math.max(e-6,0),r=Math.min(e+6,t.length);for(let o=s;o<r;o++){let a=o+1;n.push(`${a===e?">":" "} ${a}: ${t[o]}`)}return n.join(`
`)}var Sd=new ze;function E_(i){Ye._getMatrix(Sd,Ye.workingColorSpace,i);let e=`mat3( ${Sd.elements.map(t=>t.toFixed(4))} )`;switch(Ye.getTransfer(i)){case vr:return[e,"LinearTransferOETF"];case st:return[e,"sRGBTransferOETF"];default:return Ue("WebGLProgram: Unsupported color space: ",i),[e,"LinearTransferOETF"]}}function bd(i,e,t){let n=i.getShaderParameter(e,i.COMPILE_STATUS),r=(i.getShaderInfoLog(e)||"").trim();if(n&&r==="")return"";let o=/ERROR: 0:(\d+)/.exec(r);if(o){let a=parseInt(o[1]);return t.toUpperCase()+`

`+r+`

`+T_(i.getShaderSource(e),a)}else return r}function A_(i,e){let t=E_(e);return[`vec4 ${i}( vec4 value ) {`,`	return ${t[1]}( vec4( ${t[0]} * value.rgb, value.a ) );`,"}"].join(`
`)}var C_={[zr]:"Linear",[Or]:"Reinhard",[Br]:"Cineon",[gn]:"ACESFilmic",[Vr]:"AgX",[Gr]:"Neutral",[Hr]:"Custom"};function R_(i,e){let t=C_[e];return t===void 0?(Ue("WebGLProgram: Unsupported toneMapping:",e),"vec3 "+i+"( vec3 color ) { return LinearToneMapping( color ); }"):"vec3 "+i+"( vec3 color ) { return "+t+"ToneMapping( color ); }"}var tl=new P;function P_(){Ye.getLuminanceCoefficients(tl);let i=tl.x.toFixed(4),e=tl.y.toFixed(4),t=tl.z.toFixed(4);return["float luminance( const in vec3 rgb ) {",`	const vec3 weights = vec3( ${i}, ${e}, ${t} );`,"	return dot( weights, rgb );","}"].join(`
`)}function I_(i){return[i.extensionClipCullDistance?"#extension GL_ANGLE_clip_cull_distance : require":"",i.extensionMultiDraw?"#extension GL_ANGLE_multi_draw : require":""].filter(Qr).join(`
`)}function D_(i){let e=[];for(let t in i){let n=i[t];n!==!1&&e.push("#define "+t+" "+n)}return e.join(`
`)}function L_(i,e){let t={},n=i.getProgramParameter(e,i.ACTIVE_ATTRIBUTES);for(let s=0;s<n;s++){let r=i.getActiveAttrib(e,s),o=r.name,a=1;r.type===i.FLOAT_MAT2&&(a=2),r.type===i.FLOAT_MAT3&&(a=3),r.type===i.FLOAT_MAT4&&(a=4),t[o]={type:r.type,location:i.getAttribLocation(e,o),locationSize:a}}return t}function Qr(i){return i!==""}function wd(i,e){let t=e.numSpotLightShadows+e.numSpotLightMaps-e.numSpotLightShadowsWithMaps;return i.replace(/NUM_SUN_LIGHTS/g,e.numSunLights).replace(/NUM_DIR_LIGHTS/g,e.numDirLights).replace(/NUM_SPOT_LIGHTS/g,e.numSpotLights).replace(/NUM_SPOT_LIGHT_MAPS/g,e.numSpotLightMaps).replace(/NUM_SPOT_LIGHT_COORDS/g,t).replace(/NUM_RECT_AREA_LIGHTS/g,e.numRectAreaLights).replace(/NUM_POINT_LIGHTS/g,e.numPointLights).replace(/NUM_HEMI_LIGHTS/g,e.numHemiLights).replace(/NUM_SUN_LIGHT_SHADOWS/g,e.numSunLightShadows).replace(/NUM_DIR_LIGHT_SHADOWS/g,e.numDirLightShadows).replace(/NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS/g,e.numSpotLightShadowsWithMaps).replace(/NUM_SPOT_LIGHT_SHADOWS/g,e.numSpotLightShadows).replace(/NUM_POINT_LIGHT_SHADOWS/g,e.numPointLightShadows).replace(/NUM_LIGHT_PROBE_GRIDS/g,e.numLightProbeGrids)}function Td(i,e){return i.replace(/NUM_CLIPPING_PLANES/g,e.numClippingPlanes).replace(/UNION_CLIPPING_PLANES/g,e.numClippingPlanes-e.numClipIntersection)}var U_=/^[ \t]*#include +<([\w\d./]+)>/gm;function Lc(i){return i.replace(U_,N_)}function N_(i,e){let t=We[e];if(t===void 0)throw new Error("THREE.WebGLProgram: Can not resolve #include <"+e+">");return Lc(t)}var F_=/#pragma unroll_loop_start\s+for\s*\(\s*int\s+i\s*=\s*(\d+)\s*;\s*i\s*<\s*(\d+)\s*;\s*i\s*\+\+\s*\)\s*{([\s\S]+?)}\s+#pragma unroll_loop_end/g;function Ed(i){return i.replace(F_,k_)}function k_(i,e,t,n){let s="";for(let r=parseInt(e);r<parseInt(t);r++)s+=n.replace(/\[\s*i\s*\]/g,"[ "+r+" ]").replace(/UNROLLED_LOOP_INDEX/g,r);return s}function Ad(i){let e=`precision ${i.precision} float;
	precision ${i.precision} int;
	precision ${i.precision} sampler2D;
	precision ${i.precision} samplerCube;
	precision ${i.precision} sampler3D;
	precision ${i.precision} sampler2DArray;
	precision ${i.precision} sampler2DShadow;
	precision ${i.precision} samplerCubeShadow;
	precision ${i.precision} sampler2DArrayShadow;
	precision ${i.precision} isampler2D;
	precision ${i.precision} isampler3D;
	precision ${i.precision} isamplerCube;
	precision ${i.precision} isampler2DArray;
	precision ${i.precision} usampler2D;
	precision ${i.precision} usampler3D;
	precision ${i.precision} usamplerCube;
	precision ${i.precision} usampler2DArray;
	`;return i.precision==="highp"?e+=`
#define HIGH_PRECISION`:i.precision==="mediump"?e+=`
#define MEDIUM_PRECISION`:i.precision==="lowp"&&(e+=`
#define LOW_PRECISION`),e}var z_={[kr]:"SHADOWMAP_TYPE_PCF",[Ys]:"SHADOWMAP_TYPE_VSM"};function O_(i){return z_[i.shadowMapType]||"SHADOWMAP_TYPE_BASIC"}var B_={[Ks]:"ENVMAP_MODE_REFRACTION"};function H_(i){return i.envMap===!1?"ENVMAP_MODE_REFLECTION":B_[i.envMapMode]||"ENVMAP_MODE_REFLECTION"}var V_={[ac]:"ENVMAP_BLENDING_MULTIPLY",[qu]:"ENVMAP_BLENDING_MIX",[Yu]:"ENVMAP_BLENDING_ADD"};function G_(i){return i.envMap===!1?"ENVMAP_BLENDING_NONE":V_[i.combine]||"ENVMAP_BLENDING_NONE"}function W_(i,e,t,n){let s=i.getContext(),r=t.defines,o=t.vertexShader,a=t.fragmentShader,l=O_(t),c=t.envMapPMREM===!0?"ENVMAP_TYPE_PMREM":"ENVMAP_TYPE_CUBE",h=H_(t),d=G_(t),u=I_(t),f=D_(r),g=s.createProgram(),x,m,p=t.glslVersion?"#version "+t.glslVersion+`
`:"";t.isRawShaderMaterial?(x=["#define SHADER_TYPE "+t.shaderType,"#define SHADER_NAME "+t.shaderName,f].filter(Qr).join(`
`),x.length>0&&(x+=`
`),m=["#define SHADER_TYPE "+t.shaderType,"#define SHADER_NAME "+t.shaderName,f].filter(Qr).join(`
`),m.length>0&&(m+=`
`)):(x=[Ad(t),"#define SHADER_TYPE "+t.shaderType,"#define SHADER_NAME "+t.shaderName,f,t.extensionClipCullDistance?"#define USE_CLIP_DISTANCE":"",t.batching?"#define USE_BATCHING":"",t.batchingColor?"#define USE_BATCHING_COLOR":"",t.instancing?"#define USE_INSTANCING":"",t.instancingColor?"#define USE_INSTANCING_COLOR":"",t.instancingMorph?"#define USE_INSTANCING_MORPH":"",t.useFog&&t.fog?"#define USE_FOG":"",t.useFog&&t.fogExp2?"#define FOG_EXP2":"",t.map?"#define USE_MAP":"",t.envMap?"#define USE_ENVMAP":"",t.envMap?"#define "+h:"",t.lightMap?"#define USE_LIGHTMAP":"",t.aoMap?"#define USE_AOMAP":"",t.bumpMap?"#define USE_BUMPMAP":"",t.normalMap?"#define USE_NORMALMAP":"",t.normalMapObjectSpace?"#define USE_NORMALMAP_OBJECTSPACE":"",t.normalMapTangentSpace?"#define USE_NORMALMAP_TANGENTSPACE":"",t.displacementMap?"#define USE_DISPLACEMENTMAP":"",t.emissiveMap?"#define USE_EMISSIVEMAP":"",t.anisotropy?"#define USE_ANISOTROPY":"",t.anisotropyMap?"#define USE_ANISOTROPYMAP":"",t.clearcoatMap?"#define USE_CLEARCOATMAP":"",t.clearcoatRoughnessMap?"#define USE_CLEARCOAT_ROUGHNESSMAP":"",t.clearcoatNormalMap?"#define USE_CLEARCOAT_NORMALMAP":"",t.diffuseRoughnessMap?"#define USE_DIFFUSE_ROUGHNESSMAP":"",t.iridescenceMap?"#define USE_IRIDESCENCEMAP":"",t.iridescenceThicknessMap?"#define USE_IRIDESCENCE_THICKNESSMAP":"",t.specularMap?"#define USE_SPECULARMAP":"",t.specularColorMap?"#define USE_SPECULAR_COLORMAP":"",t.specularIntensityMap?"#define USE_SPECULAR_INTENSITYMAP":"",t.roughnessMap?"#define USE_ROUGHNESSMAP":"",t.metalnessMap?"#define USE_METALNESSMAP":"",t.alphaMap?"#define USE_ALPHAMAP":"",t.alphaHash?"#define USE_ALPHAHASH":"",t.transmission?"#define USE_TRANSMISSION":"",t.transmissionMap?"#define USE_TRANSMISSIONMAP":"",t.thicknessMap?"#define USE_THICKNESSMAP":"",t.sheenColorMap?"#define USE_SHEEN_COLORMAP":"",t.sheenRoughnessMap?"#define USE_SHEEN_ROUGHNESSMAP":"",t.mapUv?"#define MAP_UV "+t.mapUv:"",t.alphaMapUv?"#define ALPHAMAP_UV "+t.alphaMapUv:"",t.lightMapUv?"#define LIGHTMAP_UV "+t.lightMapUv:"",t.aoMapUv?"#define AOMAP_UV "+t.aoMapUv:"",t.emissiveMapUv?"#define EMISSIVEMAP_UV "+t.emissiveMapUv:"",t.bumpMapUv?"#define BUMPMAP_UV "+t.bumpMapUv:"",t.normalMapUv?"#define NORMALMAP_UV "+t.normalMapUv:"",t.displacementMapUv?"#define DISPLACEMENTMAP_UV "+t.displacementMapUv:"",t.metalnessMapUv?"#define METALNESSMAP_UV "+t.metalnessMapUv:"",t.roughnessMapUv?"#define ROUGHNESSMAP_UV "+t.roughnessMapUv:"",t.anisotropyMapUv?"#define ANISOTROPYMAP_UV "+t.anisotropyMapUv:"",t.clearcoatMapUv?"#define CLEARCOATMAP_UV "+t.clearcoatMapUv:"",t.clearcoatNormalMapUv?"#define CLEARCOAT_NORMALMAP_UV "+t.clearcoatNormalMapUv:"",t.clearcoatRoughnessMapUv?"#define CLEARCOAT_ROUGHNESSMAP_UV "+t.clearcoatRoughnessMapUv:"",t.diffuseRoughnessMapUv?"#define DIFFUSE_ROUGHNESSMAP_UV "+t.diffuseRoughnessMapUv:"",t.iridescenceMapUv?"#define IRIDESCENCEMAP_UV "+t.iridescenceMapUv:"",t.iridescenceThicknessMapUv?"#define IRIDESCENCE_THICKNESSMAP_UV "+t.iridescenceThicknessMapUv:"",t.sheenColorMapUv?"#define SHEEN_COLORMAP_UV "+t.sheenColorMapUv:"",t.sheenRoughnessMapUv?"#define SHEEN_ROUGHNESSMAP_UV "+t.sheenRoughnessMapUv:"",t.specularMapUv?"#define SPECULARMAP_UV "+t.specularMapUv:"",t.specularColorMapUv?"#define SPECULAR_COLORMAP_UV "+t.specularColorMapUv:"",t.specularIntensityMapUv?"#define SPECULAR_INTENSITYMAP_UV "+t.specularIntensityMapUv:"",t.transmissionMapUv?"#define TRANSMISSIONMAP_UV "+t.transmissionMapUv:"",t.thicknessMapUv?"#define THICKNESSMAP_UV "+t.thicknessMapUv:"",t.vertexTangents&&t.flatShading===!1?"#define USE_TANGENT":"",t.vertexNormals?"#define HAS_NORMAL":"",t.vertexColors?"#define USE_COLOR":"",t.vertexAlphas?"#define USE_COLOR_ALPHA":"",t.vertexUv1s?"#define USE_UV1":"",t.vertexUv2s?"#define USE_UV2":"",t.vertexUv3s?"#define USE_UV3":"",t.pointsUvs?"#define USE_POINTS_UV":"",t.flatShading?"#define FLAT_SHADED":"",t.skinning?"#define USE_SKINNING":"",t.morphTargets?"#define USE_MORPHTARGETS":"",t.morphNormals&&t.flatShading===!1?"#define USE_MORPHNORMALS":"",t.morphColors?"#define USE_MORPHCOLORS":"",t.morphTargetsCount>0?"#define MORPHTARGETS_TEXTURE_STRIDE "+t.morphTextureStride:"",t.morphTargetsCount>0?"#define MORPHTARGETS_COUNT "+t.morphTargetsCount:"",t.doubleSided?"#define DOUBLE_SIDED":"",t.flipSided?"#define FLIP_SIDED":"",t.shadowMapEnabled?"#define USE_SHADOWMAP":"",t.shadowMapEnabled?"#define "+l:"",t.sizeAttenuation?"#define USE_SIZEATTENUATION":"",t.numLightProbes>0?"#define USE_LIGHT_PROBES":"",t.logarithmicDepthBuffer?"#define USE_LOGARITHMIC_DEPTH_BUFFER":"",t.reversedDepthBuffer?"#define USE_REVERSED_DEPTH_BUFFER":"","uniform mat4 modelMatrix;","uniform mat4 modelViewMatrix;","uniform mat4 projectionMatrix;","uniform mat4 viewMatrix;","uniform mat3 normalMatrix;","uniform vec3 cameraPosition;","uniform bool isOrthographic;","#ifdef USE_INSTANCING","	attribute mat4 instanceMatrix;","#endif","#ifdef USE_INSTANCING_COLOR","	attribute vec3 instanceColor;","#endif","#ifdef USE_INSTANCING_MORPH","	uniform sampler2D morphTexture;","#endif","attribute vec3 position;","attribute vec3 normal;","attribute vec2 uv;","#ifdef USE_UV1","	attribute vec2 uv1;","#endif","#ifdef USE_UV2","	attribute vec2 uv2;","#endif","#ifdef USE_UV3","	attribute vec2 uv3;","#endif","#ifdef USE_TANGENT","	attribute vec4 tangent;","#endif","#if defined( USE_COLOR_ALPHA )","	attribute vec4 color;","#elif defined( USE_COLOR )","	attribute vec3 color;","#endif","#ifdef USE_SKINNING","	attribute vec4 skinIndex;","	attribute vec4 skinWeight;","#endif",`
`].filter(Qr).join(`
`),m=[Ad(t),"#define SHADER_TYPE "+t.shaderType,"#define SHADER_NAME "+t.shaderName,f,t.useFog&&t.fog?"#define USE_FOG":"",t.useFog&&t.fogExp2?"#define FOG_EXP2":"",t.alphaToCoverage?"#define ALPHA_TO_COVERAGE":"",t.map?"#define USE_MAP":"",t.matcap?"#define USE_MATCAP":"",t.envMap?"#define USE_ENVMAP":"",t.envMap?"#define "+c:"",t.envMap?"#define "+h:"",t.envMap?"#define "+d:"",t.envMapPMREM?"#define ENVMAP_MAX_LOD "+t.envMapMaxLod+".0":"",t.envMapPMREM?"#define ENVMAP_SIZE "+t.envMapSize+".0":"",t.lightMap?"#define USE_LIGHTMAP":"",t.aoMap?"#define USE_AOMAP":"",t.bumpMap?"#define USE_BUMPMAP":"",t.normalMap?"#define USE_NORMALMAP":"",t.normalMapObjectSpace?"#define USE_NORMALMAP_OBJECTSPACE":"",t.normalMapTangentSpace?"#define USE_NORMALMAP_TANGENTSPACE":"",t.packedNormalMap?"#define USE_PACKED_NORMALMAP":"",t.emissiveMap?"#define USE_EMISSIVEMAP":"",t.anisotropy?"#define USE_ANISOTROPY":"",t.anisotropyMap?"#define USE_ANISOTROPYMAP":"",t.clearcoat?"#define USE_CLEARCOAT":"",t.clearcoatMap?"#define USE_CLEARCOATMAP":"",t.clearcoatRoughnessMap?"#define USE_CLEARCOAT_ROUGHNESSMAP":"",t.clearcoatNormalMap?"#define USE_CLEARCOAT_NORMALMAP":"",t.diffuseRoughness?"#define USE_DIFFUSE_ROUGHNESS":"",t.diffuseRoughnessMap?"#define USE_DIFFUSE_ROUGHNESSMAP":"",t.dispersion?"#define USE_DISPERSION":"",t.retroreflection?"#define USE_RETROREFLECTION":"",t.iridescence?"#define USE_IRIDESCENCE":"",t.iridescenceMap?"#define USE_IRIDESCENCEMAP":"",t.iridescenceThicknessMap?"#define USE_IRIDESCENCE_THICKNESSMAP":"",t.specularMap?"#define USE_SPECULARMAP":"",t.specularColorMap?"#define USE_SPECULAR_COLORMAP":"",t.specularIntensityMap?"#define USE_SPECULAR_INTENSITYMAP":"",t.roughnessMap?"#define USE_ROUGHNESSMAP":"",t.metalnessMap?"#define USE_METALNESSMAP":"",t.alphaMap?"#define USE_ALPHAMAP":"",t.alphaTest?"#define USE_ALPHATEST":"",t.alphaHash?"#define USE_ALPHAHASH":"",t.sheen?"#define USE_SHEEN":"",t.sheenColorMap?"#define USE_SHEEN_COLORMAP":"",t.sheenRoughnessMap?"#define USE_SHEEN_ROUGHNESSMAP":"",t.transmission?"#define USE_TRANSMISSION":"",t.transmissionMap?"#define USE_TRANSMISSIONMAP":"",t.thicknessMap?"#define USE_THICKNESSMAP":"",t.vertexTangents&&t.flatShading===!1?"#define USE_TANGENT":"",t.vertexColors||t.instancingColor?"#define USE_COLOR":"",t.vertexAlphas||t.batchingColor?"#define USE_COLOR_ALPHA":"",t.vertexUv1s?"#define USE_UV1":"",t.vertexUv2s?"#define USE_UV2":"",t.vertexUv3s?"#define USE_UV3":"",t.pointsUvs?"#define USE_POINTS_UV":"",t.gradientMap?"#define USE_GRADIENTMAP":"",t.flatShading?"#define FLAT_SHADED":"",t.doubleSided?"#define DOUBLE_SIDED":"",t.flipSided?"#define FLIP_SIDED":"",t.shadowMapEnabled?"#define USE_SHADOWMAP":"",t.shadowMapEnabled?"#define "+l:"",t.premultipliedAlpha?"#define PREMULTIPLIED_ALPHA":"",t.numLightProbes>0?"#define USE_LIGHT_PROBES":"",t.decodeVideoTexture?"#define DECODE_VIDEO_TEXTURE":"",t.decodeVideoTextureEmissive?"#define DECODE_VIDEO_TEXTURE_EMISSIVE":"",t.logarithmicDepthBuffer?"#define USE_LOGARITHMIC_DEPTH_BUFFER":"",t.reversedDepthBuffer?"#define USE_REVERSED_DEPTH_BUFFER":"","uniform mat4 viewMatrix;","uniform vec3 cameraPosition;","uniform bool isOrthographic;",t.toneMapping!==Ni?"#define TONE_MAPPING":"",t.toneMapping!==Ni?We.tonemapping_pars_fragment:"",t.toneMapping!==Ni?R_("toneMapping",t.toneMapping):"",t.dithering?"#define DITHERING":"",t.opaque?"#define OPAQUE":"",We.colorspace_pars_fragment,A_("linearToOutputTexel",t.outputColorSpace),P_(),t.useDepthPacking?"#define DEPTH_PACKING "+t.depthPacking:"",`
`].filter(Qr).join(`
`)),o=Lc(o),o=wd(o,t),o=Td(o,t),a=Lc(a),a=wd(a,t),a=Td(a,t),o=Ed(o),a=Ed(a),t.isRawShaderMaterial!==!0&&(p=`#version 300 es
`,x=[u,"#define attribute in","#define varying out","#define texture2D texture"].join(`
`)+`
`+x,m=["#define varying in",t.glslVersion===yc?"":"layout(location = 0) out highp vec4 pc_fragColor;",t.glslVersion===yc?"":"#define gl_FragColor pc_fragColor","#define gl_FragDepthEXT gl_FragDepth","#define texture2D texture","#define textureCube texture","#define texture2DProj textureProj","#define texture2DLodEXT textureLod","#define texture2DProjLodEXT textureProjLod","#define textureCubeLodEXT textureLod","#define texture2DGradEXT textureGrad","#define texture2DProjGradEXT textureProjGrad","#define textureCubeGradEXT textureGrad"].join(`
`)+`
`+m);let y=p+x+o,E=p+m+a,_=Md(s,s.VERTEX_SHADER,y),T=Md(s,s.FRAGMENT_SHADER,E);s.attachShader(g,_),s.attachShader(g,T),t.index0AttributeName!==void 0?s.bindAttribLocation(g,0,t.index0AttributeName):t.hasPositionAttribute===!0&&s.bindAttribLocation(g,0,"position"),s.linkProgram(g);function w(R){if(i.debug.checkShaderErrors){let U=s.getProgramInfoLog(g)||"",F=s.getShaderInfoLog(_)||"",O=s.getShaderInfoLog(T)||"",C=U.trim(),k=F.trim(),X=O.trim(),H=!0,te=!0;if(s.getProgramParameter(g,s.LINK_STATUS)===!1)if(H=!1,typeof i.debug.onShaderError=="function")i.debug.onShaderError(s,g,_,T);else{let q=bd(s,_,"vertex"),J=bd(s,T,"fragment");Fe("WebGLProgram: Shader Error "+s.getError()+" - VALIDATE_STATUS "+s.getProgramParameter(g,s.VALIDATE_STATUS)+`

Material Name: `+R.name+`
Material Type: `+R.type+`

Program Info Log: `+C+`
`+q+`
`+J)}else C!==""?Ue("WebGLProgram: Program Info Log:",C):(k===""||X==="")&&(te=!1);te&&(R.diagnostics={runnable:H,programLog:C,vertexShader:{log:k,prefix:x},fragmentShader:{log:X,prefix:m}})}s.deleteShader(_),s.deleteShader(T),v=new Qs(s,g),S=L_(s,g)}let v;this.getUniforms=function(){return v===void 0&&w(this),v};let S;this.getAttributes=function(){return S===void 0&&w(this),S};let I=t.rendererExtensionParallelShaderCompile===!1;return this.isReady=function(){return I===!1&&(I=s.getProgramParameter(g,b_)),I},this.destroy=function(){n.releaseStatesOfProgram(this),s.deleteProgram(g),this.program=void 0},this.type=t.shaderType,this.name=t.shaderName,this.id=w_++,this.cacheKey=e,this.usedTimes=1,this.program=g,this.vertexShader=_,this.fragmentShader=T,this}var X_=0,Uc=class{constructor(){this.shaderCache=new Map,this.materialCache=new Map}update(e,t,n){let s=this._getShaderCacheForMaterial(e);return s.has(t)===!1&&(s.add(t),t.usedTimes++),s.has(n)===!1&&(s.add(n),n.usedTimes++),this}remove(e){let t=this.materialCache.get(e);for(let n of t)n.usedTimes--,n.usedTimes===0&&this.shaderCache.delete(n.code);return this.materialCache.delete(e),this}getVertexShaderStage(e){return this._getShaderStage(e.vertexShader)}getFragmentShaderStage(e){return this._getShaderStage(e.fragmentShader)}dispose(){this.shaderCache.clear(),this.materialCache.clear()}_getShaderCacheForMaterial(e){let t=this.materialCache,n=t.get(e);return n===void 0&&(n=new Set,t.set(e,n)),n}_getShaderStage(e){let t=this.shaderCache,n=t.get(e);return n===void 0&&(n=new Nc(e),t.set(e,n)),n}},Nc=class{constructor(e){this.id=X_++,this.code=e,this.usedTimes=0}};function q_(i){return i===Hn||i===Kr||i===jr}function Y_(i,e,t,n,s,r){let o=new zs,a=new Uc,l=new Set,c=[],h=new Map,d=n.logarithmicDepthBuffer,u={MeshDepthMaterial:"depth",MeshDistanceMaterial:"distance",MeshNormalMaterial:"normal",MeshBasicMaterial:"basic",MeshLambertMaterial:"lambert",MeshPhongMaterial:"phong",MeshToonMaterial:"toon",MeshStandardMaterial:"physical",MeshPhysicalMaterial:"physical",MeshMatcapMaterial:"matcap",LineBasicMaterial:"basic",LineDashedMaterial:"dashed",PointsMaterial:"points",ShadowMaterial:"shadow",SpriteMaterial:"sprite"};function f(v){return l.add(v),v===0?"uv":`uv${v}`}function g(v,S,I,R,U,F){let O=R.fog,C=U.geometry,k=v.isMeshStandardMaterial||v.isMeshLambertMaterial||v.isMeshPhongMaterial?R.environment:null,X=v.isMeshStandardMaterial||v.isMeshLambertMaterial&&!v.envMap||v.isMeshPhongMaterial&&!v.envMap,H=e.get(v.envMap||k,X),te=u[v.type],q=n.precision;v.precision!==null&&(q=n.getMaxPrecision(v.precision),q!==v.precision&&Ue("WebGLProgram.getParameters:",v.precision,"not supported, using",q,"instead."));let J=C.morphAttributes.position||C.morphAttributes.normal||C.morphAttributes.color,ie=J!==void 0?J.length:0,Se=0;C.morphAttributes.position!==void 0&&(Se=1),C.morphAttributes.normal!==void 0&&(Se=2),C.morphAttributes.color!==void 0&&(Se=3);let Re,Z,ae,xe;if(te){let _e=Ki[te];Re=_e.vertexShader,Z=_e.fragmentShader}else{Re=v.vertexShader,Z=v.fragmentShader;let _e=a.getVertexShaderStage(v),ft=a.getFragmentShaderStage(v);a.update(v,_e,ft),ae=_e.id,xe=ft.id}let ye=i.getRenderTarget(),se=i.state.buffers.depth.getReversed(),we=U.isInstancedMesh===!0,ke=U.isBatchedMesh===!0,De=!!v.map,tt=!!v.matcap,ct=!!H,qe=ct&&H.isPMREMTexture===!0,At=!!v.aoMap,St=!!v.lightMap,jt=!!v.bumpMap&&v.wireframe===!1,xt=!!v.normalMap,Di=!!v.displacementMap,bt=!!v.emissiveMap,oi=!!v.metalnessMap,Dt=!!v.roughnessMap,ai=v.anisotropy>0,z=v.clearcoat>0,gi=v.diffuseRoughness>0,it=v.dispersion>0,ot=v.retroreflectivity>0,pe=v.iridescence>0,yt=v.sheen>0,Ie=v.transmission>0,Ne=ai&&!!v.anisotropyMap,A=z&&!!v.clearcoatMap,M=z&&!!v.clearcoatNormalMap,B=z&&!!v.clearcoatRoughnessMap,ne=gi&&!!v.diffuseRoughnessMap,ee=pe&&!!v.iridescenceMap,ce=pe&&!!v.iridescenceThicknessMap,ue=yt&&!!v.sheenColorMap,j=yt&&!!v.sheenRoughnessMap,$=!!v.specularMap,de=!!v.specularColorMap,D=!!v.specularIntensityMap,Q=Ie&&!!v.transmissionMap,K=Ie&&!!v.thicknessMap,fe=!!v.gradientMap,le=!!v.alphaMap,he=v.alphaTest>0,Pe=!!v.alphaHash,Ge=!!v.extensions,re=Ni;v.toneMapped&&(ye===null||ye.isXRRenderTarget===!0)&&(re=i.toneMapping);let Le=qe?H.isCompressedCubeTexture?H.image[0].mipmaps:H.mipmaps:null,Ve={shaderID:te,shaderType:v.type,shaderName:v.name,vertexShader:Re,fragmentShader:Z,defines:v.defines,customVertexShaderID:ae,customFragmentShaderID:xe,isRawShaderMaterial:v.isRawShaderMaterial===!0,glslVersion:v.glslVersion,precision:q,batching:ke,batchingColor:ke&&U._colorsTexture!==null,instancing:we,instancingColor:we&&U.instanceColor!==null,instancingMorph:we&&U.morphTexture!==null,outputColorSpace:ye===null?i.outputColorSpace:ye.isXRRenderTarget===!0?ye.texture.colorSpace:Ye.workingColorSpace,alphaToCoverage:!!v.alphaToCoverage,map:De,matcap:tt,envMap:ct,envMapMode:ct&&H.mapping,envMapPMREM:qe,envMapMaxLod:qe?Le.length-1:null,envMapSize:qe?Le[0].width:null,aoMap:At,lightMap:St,bumpMap:jt,normalMap:xt,displacementMap:Di,emissiveMap:bt,normalMapObjectSpace:xt&&v.normalMapType===Ku,normalMapTangentSpace:xt&&v.normalMapType===mc,packedNormalMap:xt&&v.normalMapType===mc&&q_(v.normalMap.format),metalnessMap:oi,roughnessMap:Dt,anisotropy:ai,anisotropyMap:Ne,clearcoat:z,clearcoatMap:A,clearcoatNormalMap:M,clearcoatRoughnessMap:B,diffuseRoughness:gi,diffuseRoughnessMap:ne,dispersion:it,retroreflection:ot,iridescence:pe,iridescenceMap:ee,iridescenceThicknessMap:ce,sheen:yt,sheenColorMap:ue,sheenRoughnessMap:j,specularMap:$,specularColorMap:de,specularIntensityMap:D,transmission:Ie,transmissionMap:Q,thicknessMap:K,gradientMap:fe,opaque:v.transparent===!1&&v.blending===Zs&&v.alphaToCoverage===!1,alphaMap:le,alphaTest:he,alphaHash:Pe,combine:v.combine,mapUv:De&&f(v.map.channel),aoMapUv:At&&f(v.aoMap.channel),lightMapUv:St&&f(v.lightMap.channel),bumpMapUv:jt&&f(v.bumpMap.channel),normalMapUv:xt&&f(v.normalMap.channel),displacementMapUv:Di&&f(v.displacementMap.channel),emissiveMapUv:bt&&f(v.emissiveMap.channel),metalnessMapUv:oi&&f(v.metalnessMap.channel),roughnessMapUv:Dt&&f(v.roughnessMap.channel),anisotropyMapUv:Ne&&f(v.anisotropyMap.channel),clearcoatMapUv:A&&f(v.clearcoatMap.channel),clearcoatNormalMapUv:M&&f(v.clearcoatNormalMap.channel),clearcoatRoughnessMapUv:B&&f(v.clearcoatRoughnessMap.channel),diffuseRoughnessMapUv:ne&&f(v.diffuseRoughnessMap.channel),iridescenceMapUv:ee&&f(v.iridescenceMap.channel),iridescenceThicknessMapUv:ce&&f(v.iridescenceThicknessMap.channel),sheenColorMapUv:ue&&f(v.sheenColorMap.channel),sheenRoughnessMapUv:j&&f(v.sheenRoughnessMap.channel),specularMapUv:$&&f(v.specularMap.channel),specularColorMapUv:de&&f(v.specularColorMap.channel),specularIntensityMapUv:D&&f(v.specularIntensityMap.channel),transmissionMapUv:Q&&f(v.transmissionMap.channel),thicknessMapUv:K&&f(v.thicknessMap.channel),alphaMapUv:le&&f(v.alphaMap.channel),vertexTangents:!!C.attributes.tangent&&(xt||ai),vertexNormals:!!C.attributes.normal,vertexColors:v.vertexColors,vertexAlphas:v.vertexColors===!0&&!!C.attributes.color&&C.attributes.color.itemSize===4,pointsUvs:U.isPoints===!0&&!!C.attributes.uv&&(De||le),fog:!!O,useFog:v.fog===!0,fogExp2:!!O&&O.isFogExp2,flatShading:v.wireframe===!1&&(v.flatShading===!0||C.attributes.normal===void 0&&xt===!1&&(v.isMeshLambertMaterial||v.isMeshPhongMaterial||v.isMeshStandardMaterial||v.isMeshPhysicalMaterial)),sizeAttenuation:v.sizeAttenuation===!0,logarithmicDepthBuffer:d,reversedDepthBuffer:se,skinning:U.isSkinnedMesh===!0,hasPositionAttribute:C.attributes.position!==void 0,morphTargets:C.morphAttributes.position!==void 0,morphNormals:C.morphAttributes.normal!==void 0,morphColors:C.morphAttributes.color!==void 0,morphTargetsCount:ie,morphTextureStride:Se,numSunLights:S.sun.length,numDirLights:S.directional.length,numPointLights:S.point.length,numSpotLights:S.spot.length,numSpotLightMaps:S.spotLightMap.length,numRectAreaLights:S.rectArea.length,numHemiLights:S.hemi.length,numSunLightShadows:S.sunShadowMap.length,numDirLightShadows:S.directionalShadowMap.length,numPointLightShadows:S.pointShadowMap.length,numSpotLightShadows:S.spotShadowMap.length,numSpotLightShadowsWithMaps:S.numSpotLightShadowsWithMaps,numLightProbes:S.numLightProbes,numLightProbeGrids:F.filter(_e=>_e.texture!==null).length,numClippingPlanes:r.numPlanes,numClipIntersection:r.numIntersection,dithering:v.dithering,shadowMapEnabled:i.shadowMap.enabled&&I.length>0,shadowMapType:i.shadowMap.type,toneMapping:re,decodeVideoTexture:De&&v.map.isVideoTexture===!0&&Ye.getTransfer(v.map.colorSpace)===st,decodeVideoTextureEmissive:bt&&v.emissiveMap.isVideoTexture===!0&&Ye.getTransfer(v.emissiveMap.colorSpace)===st,premultipliedAlpha:v.premultipliedAlpha,doubleSided:v.side===Wt,flipSided:v.side===Zt,useDepthPacking:v.depthPacking>=0,depthPacking:v.depthPacking||0,index0AttributeName:v.index0AttributeName,extensionClipCullDistance:Ge&&v.extensions.clipCullDistance===!0&&t.has("WEBGL_clip_cull_distance"),extensionMultiDraw:(Ge&&v.extensions.multiDraw===!0||ke)&&t.has("WEBGL_multi_draw"),rendererExtensionParallelShaderCompile:t.has("KHR_parallel_shader_compile"),customProgramCacheKey:v.customProgramCacheKey()};return Ve.vertexUv1s=l.has(1),Ve.vertexUv2s=l.has(2),Ve.vertexUv3s=l.has(3),l.clear(),Ve}function x(v){let S=[];if(v.shaderID?S.push(v.shaderID):(S.push(v.customVertexShaderID),S.push(v.customFragmentShaderID)),v.defines!==void 0)for(let I in v.defines)S.push(I),S.push(v.defines[I]);return v.isRawShaderMaterial===!1&&(m(S,v),p(S,v),S.push(i.outputColorSpace)),S.push(v.customProgramCacheKey),S.join()}function m(v,S){v.push(S.precision),v.push(S.outputColorSpace),v.push(S.envMapMode),v.push(S.envMapPMREM),v.push(S.envMapMaxLod),v.push(S.envMapSize),v.push(S.mapUv),v.push(S.alphaMapUv),v.push(S.lightMapUv),v.push(S.aoMapUv),v.push(S.bumpMapUv),v.push(S.normalMapUv),v.push(S.displacementMapUv),v.push(S.emissiveMapUv),v.push(S.metalnessMapUv),v.push(S.roughnessMapUv),v.push(S.anisotropyMapUv),v.push(S.clearcoatMapUv),v.push(S.clearcoatNormalMapUv),v.push(S.clearcoatRoughnessMapUv),v.push(S.diffuseRoughnessMapUv),v.push(S.iridescenceMapUv),v.push(S.iridescenceThicknessMapUv),v.push(S.sheenColorMapUv),v.push(S.sheenRoughnessMapUv),v.push(S.specularMapUv),v.push(S.specularColorMapUv),v.push(S.specularIntensityMapUv),v.push(S.transmissionMapUv),v.push(S.thicknessMapUv),v.push(S.combine),v.push(S.fogExp2),v.push(S.sizeAttenuation),v.push(S.morphTargetsCount),v.push(S.numSunLights),v.push(S.numDirLights),v.push(S.numPointLights),v.push(S.numSpotLights),v.push(S.numSpotLightMaps),v.push(S.numHemiLights),v.push(S.numRectAreaLights),v.push(S.numSunLightShadows),v.push(S.numDirLightShadows),v.push(S.numPointLightShadows),v.push(S.numSpotLightShadows),v.push(S.numSpotLightShadowsWithMaps),v.push(S.numLightProbes),v.push(S.numLightProbeGrids),v.push(S.shadowMapType),v.push(S.toneMapping),v.push(S.numClippingPlanes),v.push(S.numClipIntersection),v.push(S.depthPacking)}function p(v,S){o.disableAll(),S.instancing&&o.enable(0),S.instancingColor&&o.enable(1),S.instancingMorph&&o.enable(2),S.matcap&&o.enable(3),S.envMap&&o.enable(4),S.normalMapObjectSpace&&o.enable(5),S.normalMapTangentSpace&&o.enable(6),S.clearcoat&&o.enable(7),S.iridescence&&o.enable(8),S.alphaTest&&o.enable(9),S.vertexColors&&o.enable(10),S.vertexAlphas&&o.enable(11),S.vertexUv1s&&o.enable(12),S.vertexUv2s&&o.enable(13),S.vertexUv3s&&o.enable(14),S.vertexTangents&&o.enable(15),S.anisotropy&&o.enable(16),S.alphaHash&&o.enable(17),S.batching&&o.enable(18),S.dispersion&&o.enable(19),S.retroreflection&&o.enable(24),S.diffuseRoughness&&o.enable(25),S.batchingColor&&o.enable(20),S.gradientMap&&o.enable(21),S.packedNormalMap&&o.enable(22),S.vertexNormals&&o.enable(23),v.push(o.mask),o.disableAll(),S.fog&&o.enable(0),S.useFog&&o.enable(1),S.flatShading&&o.enable(2),S.logarithmicDepthBuffer&&o.enable(3),S.reversedDepthBuffer&&o.enable(4),S.skinning&&o.enable(5),S.morphTargets&&o.enable(6),S.morphNormals&&o.enable(7),S.morphColors&&o.enable(8),S.premultipliedAlpha&&o.enable(9),S.shadowMapEnabled&&o.enable(10),S.doubleSided&&o.enable(11),S.flipSided&&o.enable(12),S.useDepthPacking&&o.enable(13),S.dithering&&o.enable(14),S.transmission&&o.enable(15),S.sheen&&o.enable(16),S.opaque&&o.enable(17),S.pointsUvs&&o.enable(18),S.decodeVideoTexture&&o.enable(19),S.decodeVideoTextureEmissive&&o.enable(20),S.alphaToCoverage&&o.enable(21),S.numLightProbeGrids>0&&o.enable(22),S.hasPositionAttribute&&o.enable(23),v.push(o.mask)}function y(v){let S=u[v.type],I;if(S){let R=Ki[S];I=xn.clone(R.uniforms)}else I=v.uniforms;return I}function E(v,S){let I=h.get(S);return I!==void 0?++I.usedTimes:(I=new W_(i,S,v,s),c.push(I),h.set(S,I)),I}function _(v){if(--v.usedTimes===0){let S=c.indexOf(v);c[S]=c[c.length-1],c.pop(),h.delete(v.cacheKey),v.destroy()}}function T(v){a.remove(v)}function w(){a.dispose()}return{getParameters:g,getProgramCacheKey:x,getUniforms:y,acquireProgram:E,releaseProgram:_,releaseShaderCache:T,programs:c,dispose:w}}function Z_(){let i=new WeakMap;function e(o){return i.has(o)}function t(o){let a=i.get(o);return a===void 0&&(a={},i.set(o,a)),a}function n(o){i.delete(o)}function s(o,a,l){i.get(o)[a]=l}function r(){i=new WeakMap}return{has:e,get:t,remove:n,update:s,dispose:r}}function K_(i,e){return i.groupOrder!==e.groupOrder?i.groupOrder-e.groupOrder:i.renderOrder!==e.renderOrder?i.renderOrder-e.renderOrder:i.material.id!==e.material.id?i.material.id-e.material.id:i.materialVariant!==e.materialVariant?i.materialVariant-e.materialVariant:i.z!==e.z?i.z-e.z:i.id-e.id}function Cd(i,e){return i.groupOrder!==e.groupOrder?i.groupOrder-e.groupOrder:i.renderOrder!==e.renderOrder?i.renderOrder-e.renderOrder:i.z!==e.z?e.z-i.z:i.id-e.id}function Rd(){let i=[],e=0,t=[],n=[],s=[];function r(){e=0,t.length=0,n.length=0,s.length=0}function o(u){let f=0;return u.isInstancedMesh&&(f+=2),u.isSkinnedMesh&&(f+=1),f}function a(u,f,g,x,m,p){let y=i[e];return y===void 0?(y={id:u.id,object:u,geometry:f,material:g,materialVariant:o(u),groupOrder:x,renderOrder:u.renderOrder,z:m,group:p},i[e]=y):(y.id=u.id,y.object=u,y.geometry=f,y.material=g,y.materialVariant=o(u),y.groupOrder=x,y.renderOrder=u.renderOrder,y.z=m,y.group=p),e++,y}function l(u,f,g,x,m,p,y){y.reversedDepth===!0&&(m=-m);let E=a(u,f,g,x,m,p);g.transmission>0?n.push(E):g.transparent===!0?s.push(E):t.push(E)}function c(u,f,g,x,m,p){let y=a(u,f,g,x,m,p);g.transmission>0?n.unshift(y):g.transparent===!0?s.unshift(y):t.unshift(y)}function h(u,f){t.length>1&&t.sort(u||K_),n.length>1&&n.sort(f||Cd),s.length>1&&s.sort(f||Cd)}function d(){for(let u=e,f=i.length;u<f;u++){let g=i[u];if(g.id===null)break;g.id=null,g.object=null,g.geometry=null,g.material=null,g.group=null}}return{opaque:t,transmissive:n,transparent:s,init:r,push:l,unshift:c,finish:d,sort:h}}function j_(){let i=new WeakMap;function e(n,s){let r=i.get(n),o;return r===void 0?(o=new Rd,i.set(n,[o])):s>=r.length?(o=new Rd,r.push(o)):o=r[s],o}function t(){i=new WeakMap}return{get:e,dispose:t}}function $_(){let i={};return{get:function(e){if(i[e.id]!==void 0)return i[e.id];let t;switch(e.type){case"SunLight":case"DirectionalLight":t={direction:new P,color:new L};break;case"SpotLight":t={position:new P,direction:new P,color:new L,distance:0,coneCos:0,penumbraCos:0,decay:0};break;case"PointLight":t={position:new P,color:new L,distance:0,decay:0};break;case"HemisphereLight":t={direction:new P,skyColor:new L,groundColor:new L};break;case"RectAreaLight":t={color:new L,position:new P,halfWidth:new P,halfHeight:new P};break}return i[e.id]=t,t}}}function J_(){let i={};return{get:function(e){if(i[e.id]!==void 0)return i[e.id];let t;switch(e.type){case"SunLight":case"DirectionalLight":t={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new oe};break;case"SpotLight":t={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new oe};break;case"PointLight":t={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new oe,shadowCameraNear:1,shadowCameraFar:1e3};break}return i[e.id]=t,t}}}var Q_=0;function eM(i,e){return(e.castShadow?2:0)-(i.castShadow?2:0)+(e.map?1:0)-(i.map?1:0)}function tM(i){let e=new $_,t=J_(),n={version:0,hash:{sunLength:-1,directionalLength:-1,pointLength:-1,spotLength:-1,rectAreaLength:-1,hemiLength:-1,numSunShadows:-1,numDirectionalShadows:-1,numPointShadows:-1,numSpotShadows:-1,numSpotMaps:-1,numLightProbes:-1},ambient:[0,0,0],probe:[],sun:[],sunShadow:[],sunShadowMap:[],sunShadowMatrix:[],sunShadowCascade:[],directional:[],directionalShadow:[],directionalShadowMap:[],directionalShadowMatrix:[],spot:[],spotLightMap:[],spotShadow:[],spotShadowMap:[],spotLightMatrix:[],rectArea:[],rectAreaLTC1:null,rectAreaLTC2:null,point:[],pointShadow:[],pointShadowMap:[],pointShadowMatrix:[],hemi:[],numSpotLightShadowsWithMaps:0,numLightProbes:0};for(let c=0;c<9;c++)n.probe.push(new P);let s=new P,r=new rt,o=new rt;function a(c){let h=0,d=0,u=0;for(let F=0;F<9;F++)n.probe[F].set(0,0,0);let f=0,g=0,x=0,m=0,p=0,y=0,E=0,_=0,T=0,w=0,v=0,S=0,I=0,R=0;c.sort(eM);for(let F=0,O=c.length;F<O;F++){let C=c[F],k=C.color,X=C.intensity,H=C.distance,te=null;if(C.shadow&&C.shadow.map&&(C.shadow.map.texture.format===Hn?te=C.shadow.map.texture:te=C.shadow.map.depthTexture||C.shadow.map.texture),C.isAmbientLight)h+=k.r*X,d+=k.g*X,u+=k.b*X;else if(C.isLightProbe){for(let q=0;q<9;q++)n.probe[q].addScaledVector(C.sh.coefficients[q],X);R++}else if(C.isSunLight){let q=e.get(C);if(q.color.copy(C.color).multiplyScalar(C.intensity),C.castShadow){let J=C.shadow,ie=t.get(C);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize.copy(J.mapSize).multiply(J.getFrameExtents()),n.sunShadow[g]=ie,n.sunShadowMap[g]=te;let Se=J.getViewportCount();for(let Re=0;Re<Se;Re++)n.sunShadowMatrix[x+Re]=J.getMatrix(Re),n.sunShadowCascade[x+Re]=J._cascadeData[Re];x+=Se,g++}n.sun[f]=q,f++}else if(C.isDirectionalLight){let q=e.get(C);if(q.color.copy(C.color).multiplyScalar(C.intensity),C.castShadow){let J=C.shadow,ie=t.get(C);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize=J.mapSize,n.directionalShadow[m]=ie,n.directionalShadowMap[m]=te,n.directionalShadowMatrix[m]=C.shadow.matrix,T++}n.directional[m]=q,m++}else if(C.isSpotLight){let q=e.get(C);q.position.setFromMatrixPosition(C.matrixWorld),q.color.copy(k).multiplyScalar(X),q.distance=H,q.coneCos=Math.cos(C.angle),q.penumbraCos=Math.cos(C.angle*(1-C.penumbra)),q.decay=C.decay,n.spot[y]=q;let J=C.shadow;if(C.map&&(n.spotLightMap[S]=C.map,S++,J.updateMatrices(C),C.castShadow&&I++),n.spotLightMatrix[y]=J.matrix,C.castShadow){let ie=t.get(C);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize=J.mapSize,n.spotShadow[y]=ie,n.spotShadowMap[y]=te,v++}y++}else if(C.isRectAreaLight){let q=e.get(C);q.color.copy(k).multiplyScalar(X),q.halfWidth.set(C.width*.5,0,0),q.halfHeight.set(0,C.height*.5,0),n.rectArea[E]=q,E++}else if(C.isPointLight){let q=e.get(C);if(q.color.copy(C.color).multiplyScalar(C.intensity),q.distance=C.distance,q.decay=C.decay,C.castShadow){let J=C.shadow,ie=t.get(C);ie.shadowIntensity=J.intensity,ie.shadowBias=J.bias,ie.shadowNormalBias=J.normalBias,ie.shadowRadius=J.radius,ie.shadowMapSize=J.mapSize,ie.shadowCameraNear=J.camera.near,ie.shadowCameraFar=J.camera.far,n.pointShadow[p]=ie,n.pointShadowMap[p]=te,n.pointShadowMatrix[p]=C.shadow.matrix,w++}n.point[p]=q,p++}else if(C.isHemisphereLight){let q=e.get(C);q.skyColor.copy(C.color).multiplyScalar(X),q.groundColor.copy(C.groundColor).multiplyScalar(X),n.hemi[_]=q,_++}}E>0&&(i.has("OES_texture_float_linear")===!0?(n.rectAreaLTC1=Me.LTC_FLOAT_1,n.rectAreaLTC2=Me.LTC_FLOAT_2):(n.rectAreaLTC1=Me.LTC_HALF_1,n.rectAreaLTC2=Me.LTC_HALF_2)),n.ambient[0]=h,n.ambient[1]=d,n.ambient[2]=u;let U=n.hash;(U.sunLength!==f||U.directionalLength!==m||U.pointLength!==p||U.spotLength!==y||U.rectAreaLength!==E||U.hemiLength!==_||U.numSunShadows!==g||U.numDirectionalShadows!==T||U.numPointShadows!==w||U.numSpotShadows!==v||U.numSpotMaps!==S||U.numLightProbes!==R)&&(n.sun.length=f,n.directional.length=m,n.spot.length=y,n.rectArea.length=E,n.point.length=p,n.hemi.length=_,n.sunShadow.length=g,n.sunShadowMap.length=g,n.sunShadowMatrix.length=x,n.sunShadowCascade.length=x,n.directionalShadow.length=T,n.directionalShadowMap.length=T,n.directionalShadowMatrix.length=T,n.pointShadow.length=w,n.pointShadowMap.length=w,n.pointShadowMatrix.length=w,n.spotShadow.length=v,n.spotShadowMap.length=v,n.spotLightMatrix.length=v+S-I,n.spotLightMap.length=S,n.numSpotLightShadowsWithMaps=I,n.numLightProbes=R,U.sunLength=f,U.directionalLength=m,U.pointLength=p,U.spotLength=y,U.rectAreaLength=E,U.hemiLength=_,U.numSunShadows=g,U.numDirectionalShadows=T,U.numPointShadows=w,U.numSpotShadows=v,U.numSpotMaps=S,U.numLightProbes=R,n.version=Q_++)}function l(c,h){let d=0,u=0,f=0,g=0,x=0,m=0,p=h.matrixWorldInverse;for(let y=0,E=c.length;y<E;y++){let _=c[y];if(_.isSunLight){let T=n.sun[d];T.direction.setFromMatrixPosition(_.matrixWorld),T.direction.transformDirection(p),d++}else if(_.isDirectionalLight){let T=n.directional[u];T.direction.setFromMatrixPosition(_.matrixWorld),s.setFromMatrixPosition(_.target.matrixWorld),T.direction.sub(s),T.direction.transformDirection(p),u++}else if(_.isSpotLight){let T=n.spot[g];T.position.setFromMatrixPosition(_.matrixWorld),T.position.applyMatrix4(p),T.direction.setFromMatrixPosition(_.matrixWorld),s.setFromMatrixPosition(_.target.matrixWorld),T.direction.sub(s),T.direction.transformDirection(p),g++}else if(_.isRectAreaLight){let T=n.rectArea[x];T.position.setFromMatrixPosition(_.matrixWorld),T.position.applyMatrix4(p),o.identity(),r.copy(_.matrixWorld),r.premultiply(p),o.extractRotation(r),T.halfWidth.set(_.width*.5,0,0),T.halfHeight.set(0,_.height*.5,0),T.halfWidth.applyMatrix4(o),T.halfHeight.applyMatrix4(o),x++}else if(_.isPointLight){let T=n.point[f];T.position.setFromMatrixPosition(_.matrixWorld),T.position.applyMatrix4(p),f++}else if(_.isHemisphereLight){let T=n.hemi[m];T.direction.setFromMatrixPosition(_.matrixWorld),T.direction.transformDirection(p),m++}}}return{setup:a,setupView:l,state:n}}function Pd(i){let e=new tM(i),t=[],n=[],s=[];function r(d){h.camera=d,t.length=0,n.length=0,s.length=0}function o(d){d.isLightProbeGrid?s.push(d):t.push(d)}function a(d){n.push(d)}function l(){e.setup(t),s.sort((d,u)=>d.priority-u.priority||d.id-u.id)}function c(d){e.setupView(t,d)}let h={lightsArray:t,shadowsArray:n,lightProbeGridArray:s,camera:null,lights:e,transmissionRenderTarget:{},textureUnits:0};return{init:r,state:h,setupLights:l,setupLightsView:c,pushLight:o,pushShadow:a}}function iM(i){let e=new WeakMap;function t(s,r=0){let o=e.get(s),a;return o===void 0?(a=new Pd(i),e.set(s,[a])):r>=o.length?(a=new Pd(i),o.push(a)):a=o[r],a}function n(){e=new WeakMap}return{get:t,dispose:n}}var nM=`void main() {
	gl_Position = vec4( position, 1.0 );
}`,sM=`uniform sampler2D shadow_pass;
uniform vec2 resolution;
uniform float radius;
void main() {
	const float samples = float( VSM_SAMPLES );
	float mean = 0.0;
	float squared_mean = 0.0;
	float uvStride = samples <= 1.0 ? 0.0 : 2.0 / ( samples - 1.0 );
	float uvStart = samples <= 1.0 ? 0.0 : - 1.0;
	for ( float i = 0.0; i < samples; i ++ ) {
		float uvOffset = uvStart + i * uvStride;
		#ifdef HORIZONTAL_PASS
			vec2 distribution = texture2D( shadow_pass, ( gl_FragCoord.xy + vec2( uvOffset, 0.0 ) * radius ) / resolution ).rg;
			mean += distribution.x;
			squared_mean += distribution.y * distribution.y + distribution.x * distribution.x;
		#else
			float depth = texture2D( shadow_pass, ( gl_FragCoord.xy + vec2( 0.0, uvOffset ) * radius ) / resolution ).r;
			mean += depth;
			squared_mean += depth * depth;
		#endif
	}
	mean = mean / samples;
	squared_mean = squared_mean / samples;
	float std_dev = sqrt( max( 0.0, squared_mean - mean * mean ) );
	gl_FragColor = vec4( mean, std_dev, 0.0, 1.0 );
}`,rM=[new P(1,0,0),new P(-1,0,0),new P(0,1,0),new P(0,-1,0),new P(0,0,1),new P(0,0,-1)],oM=[new P(0,-1,0),new P(0,-1,0),new P(0,0,1),new P(0,0,-1),new P(0,-1,0),new P(0,-1,0)],Id=new rt,Jr=new P,Rc=new P;function aM(i,e,t){let n=new Ln,s=new oe,r=new oe,o=new vt,a=new Qo,l=new ea,c={},h=t.maxTextureSize,d={[Yi]:Zt,[Zt]:Yi,[Wt]:Wt},u=new ve({defines:{VSM_SAMPLES:8},uniforms:{shadow_pass:{value:null},resolution:{value:new oe},radius:{value:4}},vertexShader:nM,fragmentShader:sM}),f=u.clone();f.defines.HORIZONTAL_PASS=1;let g=new ut;g.setAttribute("position",new He(new Float32Array([-1,-1,.5,3,-1,.5,-1,3,.5]),3));let x=new Xe(g,u),m=this;this.enabled=!1,this.autoUpdate=!0,this.needsUpdate=!1,this.type=kr;let p=this.type;this.render=function(w,v,S){if(m.enabled===!1||m.autoUpdate===!1&&m.needsUpdate===!1||w.length===0)return;this.type===da&&(Ue("WebGLShadowMap: PCFSoftShadowMap has been removed. Using PCFShadowMap instead."),this.type=kr);let I=i.getRenderTarget(),R=i.getActiveCubeFace(),U=i.getActiveMipmapLevel(),F=i.state;F.setBlending(mn),F.buffers.depth.getReversed()===!0?F.buffers.color.setClear(0,0,0,0):F.buffers.color.setClear(1,1,1,1),F.buffers.depth.setTest(!0),F.setScissorTest(!1);let O=p!==this.type;O&&v.traverse(function(C){C.material&&(Array.isArray(C.material)?C.material.forEach(k=>k.needsUpdate=!0):C.material.needsUpdate=!0)});for(let C=0,k=w.length;C<k;C++){let X=w[C],H=X.shadow;if(H===void 0){Ue("WebGLShadowMap:",X,"has no shadow.");continue}if(H.autoUpdate===!1&&H.needsUpdate===!1)continue;s.copy(H.mapSize);let te=H.getFrameExtents();s.multiply(te),r.copy(H.mapSize),(s.x>h||s.y>h)&&(s.x>h&&(r.x=Math.floor(h/te.x),s.x=r.x*te.x,H.mapSize.x=r.x),s.y>h&&(r.y=Math.floor(h/te.y),s.y=r.y*te.y,H.mapSize.y=r.y));let q=i.state.buffers.depth.getReversed();if(H.camera._reversedDepth=q,H.map===null||O===!0){if(H.map!==null&&(H.map.depthTexture!==null&&(H.map.depthTexture.dispose(),H.map.depthTexture=null),H.map.dispose()),this.type===Ys){if(X.isPointLight){Ue("WebGLShadowMap: VSM shadow maps are not supported for PointLights. Use PCF or BasicShadowMap instead.");continue}H.map=new wt(s.x,s.y,{format:Hn,type:Ut,minFilter:_t,magFilter:_t,generateMipmaps:!1}),H.map.texture.name=X.name+".shadowMap",H.map.depthTexture=new pn(s.x,s.y,Wi),H.map.depthTexture.name=X.name+".shadowMapDepth",H.map.depthTexture.format=cn,H.map.depthTexture.compareFunction=null,H.map.depthTexture.minFilter=Pt,H.map.depthTexture.magFilter=Pt}else X.isPointLight?(H.map=new eo(s.x),H.map.depthTexture=new wr(s.x,Gi)):(H.map=new wt(s.x,s.y),H.map.depthTexture=new pn(s.x,s.y,Gi)),H.map.depthTexture.name=X.name+".shadowMap",H.map.depthTexture.format=cn,this.type===kr?(H.map.depthTexture.compareFunction=q?vc:gc,H.map.depthTexture.minFilter=_t,H.map.depthTexture.magFilter=_t):(H.map.depthTexture.compareFunction=null,H.map.depthTexture.minFilter=Pt,H.map.depthTexture.magFilter=Pt);H.camera.updateProjectionMatrix()}H.map.isWebGLCubeRenderTarget!==!0&&(H.map.width!==s.x||H.map.height!==s.y)&&H.map.setSize(s.x,s.y);let J=H.map.isWebGLCubeRenderTarget?6:H.getViewportCount();X.isPointLight!==!0&&H.updateMatrices(X,S);let ie=(H.camera.layers.mask&4294967294)!==0?H.camera.layers:S.layers;for(let Se=0;Se<J;Se++){let Re=H.getCamera(Se);if(X.isPointLight){let Z=H.camera,ae=H.matrix,xe=X.distance||Z.far;xe!==Z.far&&(Z.far=xe,Z.updateProjectionMatrix()),Jr.setFromMatrixPosition(X.matrixWorld),Z.position.copy(Jr),Rc.copy(Z.position),Rc.add(rM[Se]),Z.up.copy(oM[Se]),Z.lookAt(Rc),Z.updateMatrixWorld(),ae.makeTranslation(-Jr.x,-Jr.y,-Jr.z),Id.multiplyMatrices(Z.projectionMatrix,Z.matrixWorldInverse),H._frustum.setFromProjectionMatrix(Id,Z.coordinateSystem,Z.reversedDepth)}if(H.map.isWebGLCubeRenderTarget)i.setRenderTarget(H.map,Se),i.clear();else{Se===0&&(i.setRenderTarget(H.map),i.clear());let Z=H.getViewport(Se);o.set(r.x*Z.x,r.y*Z.y,r.x*Z.z,r.y*Z.w),F.viewport(o)}n=H.getFrustum(Se),_(v,S,Re,X,ie,this.type)}H.isPointLightShadow!==!0&&this.type===Ys&&y(H,S),H.needsUpdate=!1}p=this.type,m.needsUpdate=!1,i.setRenderTarget(I,R,U)};function y(w,v){let S=e.update(x);u.defines.VSM_SAMPLES!==w.blurSamples&&(u.defines.VSM_SAMPLES=w.blurSamples,f.defines.VSM_SAMPLES=w.blurSamples,u.needsUpdate=!0,f.needsUpdate=!0),w.mapPass===null?w.mapPass=new wt(s.x,s.y,{format:Hn,type:Ut}):(w.mapPass.width!==w.map.width||w.mapPass.height!==w.map.height)&&w.mapPass.setSize(w.map.width,w.map.height),u.uniforms.shadow_pass.value=w.map.depthTexture,u.uniforms.resolution.value.set(w.map.width,w.map.height),u.uniforms.radius.value=w.radius,i.setRenderTarget(w.mapPass),i.clear(),i.renderBufferDirect(v,null,S,u,x,null),f.uniforms.shadow_pass.value=w.mapPass.texture,f.uniforms.resolution.value.set(w.map.width,w.map.height),f.uniforms.radius.value=w.radius,i.setRenderTarget(w.map),i.clear(),i.renderBufferDirect(v,null,S,f,x,null)}function E(w,v,S,I){let R=null,U=S.isPointLight===!0?w.customDistanceMaterial:w.customDepthMaterial;if(U!==void 0)R=U;else if(R=S.isPointLight===!0?l:a,i.localClippingEnabled&&v.clipShadows===!0&&Array.isArray(v.clippingPlanes)&&v.clippingPlanes.length!==0||v.displacementMap&&v.displacementScale!==0||v.alphaMap&&v.alphaTest>0||v.map&&v.alphaTest>0||v.alphaToCoverage===!0){let F=R.uuid,O=v.uuid,C=c[F];C===void 0&&(C={},c[F]=C);let k=C[O];k===void 0&&(k=R.clone(),C[O]=k,v.addEventListener("dispose",T)),R=k}if(R.visible=v.visible,R.wireframe=v.wireframe,I===Ys?R.side=v.shadowSide!==null?v.shadowSide:v.side:R.side=v.shadowSide!==null?v.shadowSide:d[v.side],R.alphaMap=v.alphaMap,R.alphaTest=v.alphaToCoverage===!0?.5:v.alphaTest,R.map=v.map,R.clipShadows=v.clipShadows,R.clippingPlanes=v.clippingPlanes,R.clipIntersection=v.clipIntersection,R.displacementMap=v.displacementMap,R.displacementScale=v.displacementScale,R.displacementBias=v.displacementBias,R.wireframeLinewidth=v.wireframeLinewidth,R.linewidth=v.linewidth,S.isPointLight===!0&&R.isMeshDistanceMaterial===!0){let F=i.properties.get(R);F.light=S}return R}function _(w,v,S,I,R,U){if(w.visible===!1)return;if(w.layers.test(R)&&(w.isMesh||w.isLine||w.isPoints)&&(w.castShadow||w.receiveShadow&&U===Ys)&&(!w.frustumCulled||w.intersectsFrustum(n))){w.modelViewMatrix.multiplyMatrices(S.matrixWorldInverse,w.matrixWorld);let C=e.update(w),k=w.material;if(Array.isArray(k)){let X=C.groups;for(let H=0,te=X.length;H<te;H++){let q=X[H],J=k[q.materialIndex];if(J&&J.visible){let ie=E(w,J,I,U);w.onBeforeShadow(i,w,v,S,C,ie,q),i.renderBufferDirect(S,null,C,ie,w,q),w.onAfterShadow(i,w,v,S,C,ie,q)}}}else if(k.visible){let X=E(w,k,I,U);w.onBeforeShadow(i,w,v,S,C,X,null),i.renderBufferDirect(S,null,C,X,w,null),w.onAfterShadow(i,w,v,S,C,X,null)}}let O=w.children;for(let C=0,k=O.length;C<k;C++)_(O[C],v,S,I,R,U)}function T(w){w.target.removeEventListener("dispose",T);for(let S in c){let I=c[S],R=w.target.uuid;R in I&&(I[R].dispose(),delete I[R])}}}function lM(i,e){function t(){let D=!1,Q=new vt,K=null,fe=new vt(0,0,0,0);return{setMask:function(le){K!==le&&!D&&(i.colorMask(le,le,le,le),K=le)},setLocked:function(le){D=le},setClear:function(le,he,Pe,Ge,re){re===!0&&(le*=Ge,he*=Ge,Pe*=Ge),Q.set(le,he,Pe,Ge),fe.equals(Q)===!1&&(i.clearColor(le,he,Pe,Ge),fe.copy(Q))},reset:function(){D=!1,K=null,fe.set(-1,0,0,0)}}}function n(){let D=!1,Q=!1,K=null,fe=null,le=null;return{setReversed:function(he){if(Q!==he){let Pe=e.get("EXT_clip_control");he?Pe.clipControlEXT(Pe.LOWER_LEFT_EXT,Pe.ZERO_TO_ONE_EXT):Pe.clipControlEXT(Pe.LOWER_LEFT_EXT,Pe.NEGATIVE_ONE_TO_ONE_EXT),Q=he;let Ge=le;le=null,this.setClear(Ge)}},getReversed:function(){return Q},setTest:function(he){he?se(i.DEPTH_TEST):we(i.DEPTH_TEST)},setMask:function(he){K!==he&&!D&&(i.depthMask(he),K=he)},setFunc:function(he){if(Q&&(he=rd[he]),fe!==he){switch(he){case zo:i.depthFunc(i.NEVER);break;case Oo:i.depthFunc(i.ALWAYS);break;case Bo:i.depthFunc(i.LESS);break;case Ps:i.depthFunc(i.LEQUAL);break;case Ho:i.depthFunc(i.EQUAL);break;case Vo:i.depthFunc(i.GEQUAL);break;case Go:i.depthFunc(i.GREATER);break;case Wo:i.depthFunc(i.NOTEQUAL);break;default:i.depthFunc(i.LEQUAL)}fe=he}},setLocked:function(he){D=he},setClear:function(he){le!==he&&(le=he,Q&&(he=1-he),i.clearDepth(he))},reset:function(){D=!1,K=null,fe=null,le=null,Q=!1}}}function s(){let D=!1,Q=null,K=null,fe=null,le=null,he=null,Pe=null,Ge=null,re=null;return{setTest:function(Le){D||(Le?se(i.STENCIL_TEST):we(i.STENCIL_TEST))},setMask:function(Le){Q!==Le&&!D&&(i.stencilMask(Le),Q=Le)},setFunc:function(Le,Ve,_e){(K!==Le||fe!==Ve||le!==_e)&&(i.stencilFunc(Le,Ve,_e),K=Le,fe=Ve,le=_e)},setOp:function(Le,Ve,_e){(he!==Le||Pe!==Ve||Ge!==_e)&&(i.stencilOp(Le,Ve,_e),he=Le,Pe=Ve,Ge=_e)},setLocked:function(Le){D=Le},setClear:function(Le){re!==Le&&(i.clearStencil(Le),re=Le)},reset:function(){D=!1,Q=null,K=null,fe=null,le=null,he=null,Pe=null,Ge=null,re=null}}}let r=new t,o=new n,a=new s,l={},c=new WeakMap,h={},d={},u={},f=new WeakMap,g=[],x=null,m=!1,p=null,y=null,E=null,_=null,T=null,w=null,v=null,S=new L(0,0,0),I=0,R=!1,U=null,F=null,O=null,C=null,k=null,X=i.getParameter(i.MAX_COMBINED_TEXTURE_IMAGE_UNITS),H=!1,te=0,q=i.getParameter(i.VERSION);q.indexOf("WebGL")!==-1?(te=parseFloat(/^WebGL (\d)/.exec(q)[1]),H=te>=1):q.indexOf("OpenGL ES")!==-1&&(te=parseFloat(/^OpenGL ES (\d)/.exec(q)[1]),H=te>=2);let J=null,ie={},Se=i.getParameter(i.SCISSOR_BOX),Re=i.getParameter(i.VIEWPORT),Z=new vt().fromArray(Se),ae=new vt().fromArray(Re);function xe(D,Q,K,fe){let le=new Uint8Array(4),he=i.createTexture();i.bindTexture(D,he),i.texParameteri(D,i.TEXTURE_MIN_FILTER,i.NEAREST),i.texParameteri(D,i.TEXTURE_MAG_FILTER,i.NEAREST);for(let Pe=0;Pe<K;Pe++)D===i.TEXTURE_3D||D===i.TEXTURE_2D_ARRAY?i.texImage3D(Q,0,i.RGBA,1,1,fe,0,i.RGBA,i.UNSIGNED_BYTE,le):i.texImage2D(Q+Pe,0,i.RGBA,1,1,0,i.RGBA,i.UNSIGNED_BYTE,le);return he}let ye={};ye[i.TEXTURE_2D]=xe(i.TEXTURE_2D,i.TEXTURE_2D,1),ye[i.TEXTURE_CUBE_MAP]=xe(i.TEXTURE_CUBE_MAP,i.TEXTURE_CUBE_MAP_POSITIVE_X,6),ye[i.TEXTURE_2D_ARRAY]=xe(i.TEXTURE_2D_ARRAY,i.TEXTURE_2D_ARRAY,1,1),ye[i.TEXTURE_3D]=xe(i.TEXTURE_3D,i.TEXTURE_3D,1,1),r.setClear(0,0,0,1),o.setClear(1),a.setClear(0),se(i.DEPTH_TEST),o.setFunc(Ps),jt(!1),xt(ic),se(i.CULL_FACE),At(mn);function se(D){h[D]!==!0&&(i.enable(D),h[D]=!0)}function we(D){h[D]!==!1&&(i.disable(D),h[D]=!1)}function ke(D,Q){return u[D]!==Q?(i.bindFramebuffer(D,Q),u[D]=Q,D===i.DRAW_FRAMEBUFFER&&(u[i.FRAMEBUFFER]=Q),D===i.FRAMEBUFFER&&(u[i.DRAW_FRAMEBUFFER]=Q),!0):!1}function De(D,Q){let K=g,fe=!1;if(D){K=f.get(Q),K===void 0&&(K=[],f.set(Q,K));let le=D.textures;if(K.length!==le.length||K[0]!==i.COLOR_ATTACHMENT0){for(let he=0,Pe=le.length;he<Pe;he++)K[he]=i.COLOR_ATTACHMENT0+he;K.length=le.length,fe=!0}}else K[0]!==i.BACK&&(K[0]=i.BACK,fe=!0);fe&&i.drawBuffers(K)}function tt(D){return x!==D?(i.useProgram(D),x=D,!0):!1}let ct={[ls]:i.FUNC_ADD,[Ru]:i.FUNC_SUBTRACT,[Pu]:i.FUNC_REVERSE_SUBTRACT};ct[Iu]=i.MIN,ct[Du]=i.MAX;let qe={[Lu]:i.ZERO,[Uu]:i.ONE,[Nu]:i.SRC_COLOR,[rc]:i.SRC_ALPHA,[Hu]:i.SRC_ALPHA_SATURATE,[Ou]:i.DST_COLOR,[ku]:i.DST_ALPHA,[Fu]:i.ONE_MINUS_SRC_COLOR,[oc]:i.ONE_MINUS_SRC_ALPHA,[Bu]:i.ONE_MINUS_DST_COLOR,[zu]:i.ONE_MINUS_DST_ALPHA,[Vu]:i.CONSTANT_COLOR,[Gu]:i.ONE_MINUS_CONSTANT_COLOR,[Wu]:i.CONSTANT_ALPHA,[Xu]:i.ONE_MINUS_CONSTANT_ALPHA};function At(D,Q,K,fe,le,he,Pe,Ge,re,Le){if(D===mn){m===!0&&(we(i.BLEND),m=!1);return}if(m===!1&&(se(i.BLEND),m=!0),D!==Cu){if(D!==p||Le!==R){if((y!==ls||T!==ls)&&(i.blendEquation(i.FUNC_ADD),y=ls,T=ls),Le)switch(D){case Zs:i.blendFuncSeparate(i.ONE,i.ONE_MINUS_SRC_ALPHA,i.ONE,i.ONE_MINUS_SRC_ALPHA);break;case Lt:i.blendFunc(i.ONE,i.ONE);break;case nc:i.blendFuncSeparate(i.ZERO,i.ONE_MINUS_SRC_COLOR,i.ZERO,i.ONE);break;case sc:i.blendFuncSeparate(i.DST_COLOR,i.ONE_MINUS_SRC_ALPHA,i.ZERO,i.ONE);break;default:Fe("WebGLState: Invalid blending: ",D);break}else switch(D){case Zs:i.blendFuncSeparate(i.SRC_ALPHA,i.ONE_MINUS_SRC_ALPHA,i.ONE,i.ONE_MINUS_SRC_ALPHA);break;case Lt:i.blendFuncSeparate(i.SRC_ALPHA,i.ONE,i.ONE,i.ONE);break;case nc:Fe("WebGLState: SubtractiveBlending requires material.premultipliedAlpha = true");break;case sc:Fe("WebGLState: MultiplyBlending requires material.premultipliedAlpha = true");break;default:Fe("WebGLState: Invalid blending: ",D);break}E=null,_=null,w=null,v=null,S.set(0,0,0),I=0,p=D,R=Le}return}le=le||Q,he=he||K,Pe=Pe||fe,(Q!==y||le!==T)&&(i.blendEquationSeparate(ct[Q],ct[le]),y=Q,T=le),(K!==E||fe!==_||he!==w||Pe!==v)&&(i.blendFuncSeparate(qe[K],qe[fe],qe[he],qe[Pe]),E=K,_=fe,w=he,v=Pe),(Ge.equals(S)===!1||re!==I)&&(i.blendColor(Ge.r,Ge.g,Ge.b,re),S.copy(Ge),I=re),p=D,R=!1}function St(D,Q){D.side===Wt?we(i.CULL_FACE):se(i.CULL_FACE);let K=D.side===Zt;Q&&(K=!K),jt(K),D.blending===Zs&&D.transparent===!1?At(mn):At(D.blending,D.blendEquation,D.blendSrc,D.blendDst,D.blendEquationAlpha,D.blendSrcAlpha,D.blendDstAlpha,D.blendColor,D.blendAlpha,D.premultipliedAlpha),o.setFunc(D.depthFunc),o.setTest(D.depthTest),o.setMask(D.depthWrite),r.setMask(D.colorWrite);let fe=D.stencilWrite;a.setTest(fe),fe&&(a.setMask(D.stencilWriteMask),a.setFunc(D.stencilFunc,D.stencilRef,D.stencilFuncMask),a.setOp(D.stencilFail,D.stencilZFail,D.stencilZPass)),bt(D.polygonOffset,D.polygonOffsetFactor,D.polygonOffsetUnits),D.alphaToCoverage===!0?se(i.SAMPLE_ALPHA_TO_COVERAGE):we(i.SAMPLE_ALPHA_TO_COVERAGE)}function jt(D){U!==D&&(D?i.frontFace(i.CW):i.frontFace(i.CCW),U=D)}function xt(D){D!==Eu?(se(i.CULL_FACE),D!==F&&(D===ic?i.cullFace(i.BACK):D===Au?i.cullFace(i.FRONT):i.cullFace(i.FRONT_AND_BACK))):we(i.CULL_FACE),F=D}function Di(D){D!==O&&(H&&i.lineWidth(D),O=D)}function bt(D,Q,K){D?(se(i.POLYGON_OFFSET_FILL),(C!==Q||k!==K)&&(C=Q,k=K,o.getReversed()&&(Q=-Q,K=-K),i.polygonOffset(Q,K))):we(i.POLYGON_OFFSET_FILL)}function oi(D){D?se(i.SCISSOR_TEST):we(i.SCISSOR_TEST)}function Dt(D){D===void 0&&(D=i.TEXTURE0+X-1),J!==D&&(i.activeTexture(D),J=D)}function ai(D,Q,K){K===void 0&&(J===null?K=i.TEXTURE0+X-1:K=J);let fe=ie[K];fe===void 0&&(fe={type:void 0,texture:void 0},ie[K]=fe),(fe.type!==D||fe.texture!==Q)&&(J!==K&&(i.activeTexture(K),J=K),i.bindTexture(D,Q||ye[D]),fe.type=D,fe.texture=Q)}function z(){let D=ie[J];D!==void 0&&D.type!==void 0&&(i.bindTexture(D.type,null),D.type=void 0,D.texture=void 0)}function gi(){try{i.compressedTexImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function it(){try{i.compressedTexImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function ot(){try{i.texSubImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function pe(){try{i.texSubImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function yt(){try{i.compressedTexSubImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function Ie(){try{i.compressedTexSubImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function Ne(){try{i.texStorage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function A(){try{i.texStorage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function M(){try{i.texImage2D(...arguments)}catch(D){Fe("WebGLState:",D)}}function B(){try{i.texImage3D(...arguments)}catch(D){Fe("WebGLState:",D)}}function ne(D){return d[D]!==void 0?d[D]:i.getParameter(D)}function ee(D,Q){d[D]!==Q&&(i.pixelStorei(D,Q),d[D]=Q)}function ce(D){Z.equals(D)===!1&&(i.scissor(D.x,D.y,D.z,D.w),Z.copy(D))}function ue(D){ae.equals(D)===!1&&(i.viewport(D.x,D.y,D.z,D.w),ae.copy(D))}function j(D,Q){let K=c.get(Q);K===void 0&&(K=new WeakMap,c.set(Q,K));let fe=K.get(D);fe===void 0&&(fe=i.getUniformBlockIndex(Q,D.name),i.uniformBlockBinding(Q,fe,fe),K.set(D,fe))}function $(D,Q,K){let le=c.get(Q).get(D);l[le]!==K&&(i.bindBufferBase(i.UNIFORM_BUFFER,le,K),l[le]=K)}function de(){i.disable(i.BLEND),i.disable(i.CULL_FACE),i.disable(i.DEPTH_TEST),i.disable(i.POLYGON_OFFSET_FILL),i.disable(i.SCISSOR_TEST),i.disable(i.STENCIL_TEST),i.disable(i.SAMPLE_ALPHA_TO_COVERAGE),i.blendEquation(i.FUNC_ADD),i.blendFunc(i.ONE,i.ZERO),i.blendFuncSeparate(i.ONE,i.ZERO,i.ONE,i.ZERO),i.blendColor(0,0,0,0),i.colorMask(!0,!0,!0,!0),i.clearColor(0,0,0,0),i.depthMask(!0),i.depthFunc(i.LESS),o.setReversed(!1),i.clearDepth(1),i.stencilMask(4294967295),i.stencilFunc(i.ALWAYS,0,4294967295),i.stencilOp(i.KEEP,i.KEEP,i.KEEP),i.clearStencil(0),i.cullFace(i.BACK),i.frontFace(i.CCW),i.polygonOffset(0,0),i.activeTexture(i.TEXTURE0),i.bindFramebuffer(i.FRAMEBUFFER,null),i.bindFramebuffer(i.DRAW_FRAMEBUFFER,null),i.bindFramebuffer(i.READ_FRAMEBUFFER,null),i.useProgram(null),i.lineWidth(1),i.scissor(0,0,i.canvas.width,i.canvas.height),i.viewport(0,0,i.canvas.width,i.canvas.height),i.pixelStorei(i.PACK_ALIGNMENT,4),i.pixelStorei(i.UNPACK_ALIGNMENT,4),i.pixelStorei(i.UNPACK_FLIP_Y_WEBGL,!1),i.pixelStorei(i.UNPACK_PREMULTIPLY_ALPHA_WEBGL,!1),i.pixelStorei(i.UNPACK_COLORSPACE_CONVERSION_WEBGL,i.BROWSER_DEFAULT_WEBGL),i.pixelStorei(i.PACK_ROW_LENGTH,0),i.pixelStorei(i.PACK_SKIP_PIXELS,0),i.pixelStorei(i.PACK_SKIP_ROWS,0),i.pixelStorei(i.UNPACK_ROW_LENGTH,0),i.pixelStorei(i.UNPACK_IMAGE_HEIGHT,0),i.pixelStorei(i.UNPACK_SKIP_PIXELS,0),i.pixelStorei(i.UNPACK_SKIP_ROWS,0),i.pixelStorei(i.UNPACK_SKIP_IMAGES,0),h={},d={},J=null,ie={},u={},l={},f=new WeakMap,g=[],x=null,m=!1,p=null,y=null,E=null,_=null,T=null,w=null,v=null,S=new L(0,0,0),I=0,R=!1,U=null,F=null,O=null,C=null,k=null,Z.set(0,0,i.canvas.width,i.canvas.height),ae.set(0,0,i.canvas.width,i.canvas.height),r.reset(),o.reset(),a.reset()}return{buffers:{color:r,depth:o,stencil:a},enable:se,disable:we,bindFramebuffer:ke,drawBuffers:De,useProgram:tt,setBlending:At,setMaterial:St,setFlipSided:jt,setCullFace:xt,setLineWidth:Di,setPolygonOffset:bt,setScissorTest:oi,activeTexture:Dt,bindTexture:ai,unbindTexture:z,compressedTexImage2D:gi,compressedTexImage3D:it,texImage2D:M,texImage3D:B,pixelStorei:ee,getParameter:ne,updateUBOMapping:j,uniformBlockBinding:$,texStorage2D:Ne,texStorage3D:A,texSubImage2D:ot,texSubImage3D:pe,compressedTexSubImage2D:yt,compressedTexSubImage3D:Ie,scissor:ce,viewport:ue,reset:de}}function cM(i,e,t,n,s,r,o){let a=e.has("WEBGL_multisampled_render_to_texture")?e.get("WEBGL_multisampled_render_to_texture"):null,l=typeof navigator>"u"?!1:/OculusBrowser/g.test(navigator.userAgent),c=new oe,h=new WeakMap,d=new Set,u,f=new WeakMap,g=new Set,x=new FinalizationRegistry(A=>g.delete(A)),m=!1;try{m=typeof OffscreenCanvas<"u"&&new OffscreenCanvas(1,1).getContext("2d")!==null}catch{}function p(A,M){return m?new OffscreenCanvas(A,M):xr("canvas")}function y(A,M,B){let ne=1,ee=Ne(A);if((ee.width>B||ee.height>B)&&(ne=B/Math.max(ee.width,ee.height)),ne<1)if(typeof HTMLImageElement<"u"&&A instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&A instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&A instanceof ImageBitmap||typeof VideoFrame<"u"&&A instanceof VideoFrame){let ce=Math.floor(ne*ee.width),ue=Math.floor(ne*ee.height);u===void 0&&(u=p(ce,ue));let j=M?p(ce,ue):u;return j.width=ce,j.height=ue,j.getContext("2d").drawImage(A,0,0,ce,ue),Ue("WebGLRenderer: Texture has been resized from ("+ee.width+"x"+ee.height+") to ("+ce+"x"+ue+")."),j}else return"data"in A&&Ue("WebGLRenderer: Image in DataTexture is too big ("+ee.width+"x"+ee.height+")."),A;return A}function E(A){return A.generateMipmaps}function _(A){i.generateMipmap(A)}function T(A){return A.isWebGLCubeRenderTarget?i.TEXTURE_CUBE_MAP:A.isWebGL3DRenderTarget?i.TEXTURE_3D:A.isWebGLArrayRenderTarget||A.isCompressedArrayTexture?i.TEXTURE_2D_ARRAY:i.TEXTURE_2D}function w(A,M,B,ne,ee,ce=!1){if(A!==null){if(i[A]!==void 0)return i[A];Ue("WebGLRenderer: Attempt to use non-existing WebGL internal format '"+A+"'")}let ue;ne&&(ue=e.get("EXT_texture_norm16"),ue||Ue("WebGLRenderer: Unable to use normalized textures without EXT_texture_norm16 extension"));let j=M;if(M===i.RED&&(B===i.FLOAT&&(j=i.R32F),B===i.HALF_FLOAT&&(j=i.R16F),B===i.UNSIGNED_BYTE&&(j=i.R8),B===i.UNSIGNED_SHORT&&ue&&(j=ue.R16_EXT),B===i.SHORT&&ue&&(j=ue.R16_SNORM_EXT)),M===i.RED_INTEGER&&(B===i.UNSIGNED_BYTE&&(j=i.R8UI),B===i.UNSIGNED_SHORT&&(j=i.R16UI),B===i.UNSIGNED_INT&&(j=i.R32UI),B===i.BYTE&&(j=i.R8I),B===i.SHORT&&(j=i.R16I),B===i.INT&&(j=i.R32I)),M===i.RG&&(B===i.FLOAT&&(j=i.RG32F),B===i.HALF_FLOAT&&(j=i.RG16F),B===i.UNSIGNED_BYTE&&(j=i.RG8),B===i.UNSIGNED_SHORT&&ue&&(j=ue.RG16_EXT),B===i.SHORT&&ue&&(j=ue.RG16_SNORM_EXT)),M===i.RG_INTEGER&&(B===i.UNSIGNED_BYTE&&(j=i.RG8UI),B===i.UNSIGNED_SHORT&&(j=i.RG16UI),B===i.UNSIGNED_INT&&(j=i.RG32UI),B===i.BYTE&&(j=i.RG8I),B===i.SHORT&&(j=i.RG16I),B===i.INT&&(j=i.RG32I)),M===i.RGB_INTEGER&&(B===i.UNSIGNED_BYTE&&(j=i.RGB8UI),B===i.UNSIGNED_SHORT&&(j=i.RGB16UI),B===i.UNSIGNED_INT&&(j=i.RGB32UI),B===i.BYTE&&(j=i.RGB8I),B===i.SHORT&&(j=i.RGB16I),B===i.INT&&(j=i.RGB32I)),M===i.RGBA_INTEGER&&(B===i.UNSIGNED_BYTE&&(j=i.RGBA8UI),B===i.UNSIGNED_SHORT&&(j=i.RGBA16UI),B===i.UNSIGNED_INT&&(j=i.RGBA32UI),B===i.BYTE&&(j=i.RGBA8I),B===i.SHORT&&(j=i.RGBA16I),B===i.INT&&(j=i.RGBA32I)),M===i.RGB&&(B===i.UNSIGNED_SHORT&&ue&&(j=ue.RGB16_EXT),B===i.SHORT&&ue&&(j=ue.RGB16_SNORM_EXT),B===i.UNSIGNED_INT_5_9_9_9_REV&&(j=i.RGB9_E5),B===i.UNSIGNED_INT_10F_11F_11F_REV&&(j=i.R11F_G11F_B10F)),M===i.RGBA){let $=ce?vr:Ye.getTransfer(ee);B===i.FLOAT&&(j=i.RGBA32F),B===i.HALF_FLOAT&&(j=i.RGBA16F),B===i.UNSIGNED_BYTE&&(j=$===st?i.SRGB8_ALPHA8:i.RGBA8),B===i.UNSIGNED_SHORT&&ue&&(j=ue.RGBA16_EXT),B===i.SHORT&&ue&&(j=ue.RGBA16_SNORM_EXT),B===i.UNSIGNED_SHORT_4_4_4_4&&(j=i.RGBA4),B===i.UNSIGNED_SHORT_5_5_5_1&&(j=i.RGB5_A1)}return(j===i.R16F||j===i.R32F||j===i.RG16F||j===i.RG32F||j===i.RGBA16F||j===i.RGBA32F)&&e.get("EXT_color_buffer_float"),j}function v(A,M){let B;return A?M===null||M===Gi||M===us?B=i.DEPTH24_STENCIL8:M===Wi?B=i.DEPTH32F_STENCIL8:M===$s&&(B=i.DEPTH24_STENCIL8,Ue("DepthTexture: 16 bit depth attachment is not supported with stencil. Using 24-bit attachment.")):M===null||M===Gi||M===us?B=i.DEPTH_COMPONENT24:M===Wi?B=i.DEPTH_COMPONENT32F:M===$s&&(B=i.DEPTH_COMPONENT16),B}function S(A,M){return E(A)===!0||A.isFramebufferTexture&&A.minFilter!==Pt&&A.minFilter!==_t?Math.log2(Math.max(M.width,M.height))+1:A.mipmaps.length>0?A.mipmaps.length:A.isCompressedTexture&&Array.isArray(A.image)?M.mipmaps.length:1}function I(A){let M=new WeakRef(A);n.get(A).__ref=M,g.add(M),x.register(A,M,M)}function R(A){let M=n.get(A).__ref;M!==void 0&&(g.delete(M),x.unregister(M))}function U(A){O(A.target)}function F(A){C(A.target)}function O(A){A.removeEventListener("dispose",U),R(A),X(A),A.isVideoTexture&&h.delete(A),A.isHTMLTexture&&d.delete(A)}function C(A){A.removeEventListener("dispose",F),R(A),te(A)}function k(){for(let A of g){let M=A.deref();M!==void 0&&(M.isRenderTarget===!0?C(M):O(M))}g.clear(),d.clear()}function X(A){let M=n.get(A);if(M.__webglInit===void 0)return;let B=A.source,ne=f.get(B);if(ne){let ee=ne[M.__cacheKey];ee.usedTimes--,ee.usedTimes===0&&H(A),Object.keys(ne).length===0&&f.delete(B)}n.remove(A)}function H(A){let M=n.get(A);i.deleteTexture(M.__webglTexture);let B=A.source,ne=f.get(B);delete ne[M.__cacheKey],o.memory.textures--}function te(A){let M=n.get(A);M.__depthDisposeCallback&&M.__depthDisposeCallback();let B=A.depthTexture;if(B&&B.renderTarget===A&&O(B),A.isWebGLCubeRenderTarget)for(let ee=0;ee<6;ee++){if(Array.isArray(M.__webglFramebuffer[ee]))for(let ce=0;ce<M.__webglFramebuffer[ee].length;ce++)i.deleteFramebuffer(M.__webglFramebuffer[ee][ce]);else i.deleteFramebuffer(M.__webglFramebuffer[ee]);M.__webglDepthbuffer&&i.deleteRenderbuffer(M.__webglDepthbuffer[ee])}else{if(Array.isArray(M.__webglFramebuffer))for(let ee=0;ee<M.__webglFramebuffer.length;ee++)i.deleteFramebuffer(M.__webglFramebuffer[ee]);else i.deleteFramebuffer(M.__webglFramebuffer);if(M.__webglDepthbuffer&&i.deleteRenderbuffer(M.__webglDepthbuffer),M.__webglMultisampledFramebuffer&&i.deleteFramebuffer(M.__webglMultisampledFramebuffer),M.__webglColorRenderbuffer)for(let ee=0;ee<M.__webglColorRenderbuffer.length;ee++)M.__webglColorRenderbuffer[ee]&&i.deleteRenderbuffer(M.__webglColorRenderbuffer[ee]);M.__webglDepthRenderbuffer&&i.deleteRenderbuffer(M.__webglDepthRenderbuffer)}let ne=A.textures;for(let ee=0,ce=ne.length;ee<ce;ee++){let ue=n.get(ne[ee]);ue.__webglTexture&&(i.deleteTexture(ue.__webglTexture),o.memory.textures--),n.remove(ne[ee])}n.remove(A)}let q=0;function J(){q=0}function ie(){return q}function Se(A){q=A}function Re(){let A=q;return A>=s.maxTextures&&Ue("WebGLTextures: Trying to use "+(A+1)+" texture units while this GPU supports only "+s.maxTextures),q+=1,A}function Z(A){let M=[];return M.push(A.wrapS),M.push(A.wrapT),M.push(A.wrapR||0),M.push(A.magFilter),M.push(A.minFilter),M.push(A.anisotropy),M.push(A.internalFormat),M.push(A.format),M.push(A.type),M.push(A.generateMipmaps),M.push(A.mipmapsAutoUpdate),M.push(A.premultiplyAlpha),M.push(A.flipY),M.push(A.unpackAlignment),M.push(A.colorSpace),M.join()}function ae(A,M){let B=n.get(A);if(A.isVideoTexture&&yt(A),A.isRenderTargetTexture===!1&&A.isExternalTexture!==!0&&A.version>0&&B.__version!==A.version){let ne=A.image;if(ne===null)Ue("WebGLRenderer: Texture marked for update but no image data found.");else if(ne.complete===!1)Ue("WebGLRenderer: Texture marked for update but image is incomplete");else{St(B,A,M);return}}else A.isExternalTexture&&(B.__webglTexture=A.sourceTexture?A.sourceTexture:null);t.bindTexture(i.TEXTURE_2D,B.__webglTexture,i.TEXTURE0+M)}function xe(A,M){let B=n.get(A);if(A.isRenderTargetTexture===!1&&A.version>0&&B.__version!==A.version){St(B,A,M);return}else A.isExternalTexture&&(B.__webglTexture=A.sourceTexture?A.sourceTexture:null);t.bindTexture(i.TEXTURE_2D_ARRAY,B.__webglTexture,i.TEXTURE0+M)}function ye(A,M){let B=n.get(A);if(A.isRenderTargetTexture===!1&&A.version>0&&B.__version!==A.version){St(B,A,M);return}t.bindTexture(i.TEXTURE_3D,B.__webglTexture,i.TEXTURE0+M)}function se(A,M){let B=n.get(A);if(A.version>0&&B.__version!==A.version){jt(B,A,M);return}t.bindTexture(i.TEXTURE_CUBE_MAP,B.__webglTexture,i.TEXTURE0+M)}let we={[Is]:i.REPEAT,[vi]:i.CLAMP_TO_EDGE,[Ds]:i.MIRRORED_REPEAT},ke={[Pt]:i.NEAREST,[ma]:i.NEAREST_MIPMAP_NEAREST,[hs]:i.NEAREST_MIPMAP_LINEAR,[_t]:i.LINEAR,[js]:i.LINEAR_MIPMAP_NEAREST,[di]:i.LINEAR_MIPMAP_LINEAR},De={[ju]:i.NEVER,[xc]:i.ALWAYS,[$u]:i.LESS,[gc]:i.LEQUAL,[Ju]:i.EQUAL,[vc]:i.GEQUAL,[Qu]:i.GREATER,[ed]:i.NOTEQUAL};function tt(A,M){if(M.type===Wi&&e.has("OES_texture_float_linear")===!1&&(M.magFilter===_t||M.magFilter===js||M.magFilter===hs||M.magFilter===di||M.minFilter===_t||M.minFilter===js||M.minFilter===hs||M.minFilter===di)&&Ue("WebGLRenderer: Unable to use linear filtering with floating point textures. OES_texture_float_linear not supported on this device."),i.texParameteri(A,i.TEXTURE_WRAP_S,we[M.wrapS]),i.texParameteri(A,i.TEXTURE_WRAP_T,we[M.wrapT]),(A===i.TEXTURE_3D||A===i.TEXTURE_2D_ARRAY)&&i.texParameteri(A,i.TEXTURE_WRAP_R,we[M.wrapR]),i.texParameteri(A,i.TEXTURE_MAG_FILTER,ke[M.magFilter]),i.texParameteri(A,i.TEXTURE_MIN_FILTER,ke[M.minFilter]),M.compareFunction&&(i.texParameteri(A,i.TEXTURE_COMPARE_MODE,i.COMPARE_REF_TO_TEXTURE),i.texParameteri(A,i.TEXTURE_COMPARE_FUNC,De[M.compareFunction])),e.has("EXT_texture_filter_anisotropic")===!0){if(M.magFilter===Pt||M.minFilter!==hs&&M.minFilter!==di||M.type===Wi&&e.has("OES_texture_float_linear")===!1)return;if(M.anisotropy>1||n.get(M).__currentAnisotropy){let B=e.get("EXT_texture_filter_anisotropic");i.texParameterf(A,B.TEXTURE_MAX_ANISOTROPY_EXT,Math.min(M.anisotropy,s.getMaxAnisotropy())),n.get(M).__currentAnisotropy=M.anisotropy}}}function ct(A,M){let B=!1;A.__webglInit===void 0&&(A.__webglInit=!0,M.addEventListener("dispose",U),I(M));let ne=M.source,ee=f.get(ne);ee===void 0&&(ee={},f.set(ne,ee));let ce=Z(M);if(ce!==A.__cacheKey){ee[ce]===void 0&&(ee[ce]={texture:i.createTexture(),usedTimes:0},o.memory.textures++,B=!0),ee[ce].usedTimes++;let ue=ee[A.__cacheKey];ue!==void 0&&(ee[A.__cacheKey].usedTimes--,ue.usedTimes===0&&H(M)),A.__cacheKey=ce,A.__webglTexture=ee[ce].texture}return B}function qe(A,M,B){return Math.floor(Math.floor(A/B)/M)}function At(A,M,B,ne){let ce=A.updateRanges;if(ce.length===0)t.texSubImage2D(i.TEXTURE_2D,0,0,0,M.width,M.height,B,ne,M.data);else{ce.sort((D,Q)=>D.start-Q.start);let ue=0;for(let D=1;D<ce.length;D++){let Q=ce[ue],K=ce[D],fe=Q.start+Q.count,le=qe(K.start,M.width,4),he=qe(Q.start,M.width,4);K.start<=fe+1&&le===he&&qe(K.start+K.count-1,M.width,4)===le?Q.count=Math.max(Q.count,K.start+K.count-Q.start):(++ue,ce[ue]=K)}ce.length=ue+1;let j=t.getParameter(i.UNPACK_ROW_LENGTH),$=t.getParameter(i.UNPACK_SKIP_PIXELS),de=t.getParameter(i.UNPACK_SKIP_ROWS);t.pixelStorei(i.UNPACK_ROW_LENGTH,M.width);for(let D=0,Q=ce.length;D<Q;D++){let K=ce[D],fe=Math.floor(K.start/4),le=Math.ceil(K.count/4),he=fe%M.width,Pe=Math.floor(fe/M.width),Ge=le,re=1;t.pixelStorei(i.UNPACK_SKIP_PIXELS,he),t.pixelStorei(i.UNPACK_SKIP_ROWS,Pe),t.texSubImage2D(i.TEXTURE_2D,0,he,Pe,Ge,re,B,ne,M.data)}A.clearUpdateRanges(),t.pixelStorei(i.UNPACK_ROW_LENGTH,j),t.pixelStorei(i.UNPACK_SKIP_PIXELS,$),t.pixelStorei(i.UNPACK_SKIP_ROWS,de)}}function St(A,M,B){let ne=i.TEXTURE_2D;(M.isDataArrayTexture||M.isCompressedArrayTexture)&&(ne=i.TEXTURE_2D_ARRAY),M.isData3DTexture&&(ne=i.TEXTURE_3D);let ee=ct(A,M),ce=M.source;t.bindTexture(ne,A.__webglTexture,i.TEXTURE0+B);let ue=n.get(ce);if(ce.version!==ue.__version||ee===!0){if(t.activeTexture(i.TEXTURE0+B),(typeof ImageBitmap<"u"&&M.image instanceof ImageBitmap)===!1){let re=Ye.getPrimaries(Ye.workingColorSpace),Le=M.colorSpace===fi?null:Ye.getPrimaries(M.colorSpace),Ve=M.colorSpace===fi||re===Le?i.NONE:i.BROWSER_DEFAULT_WEBGL;t.pixelStorei(i.UNPACK_FLIP_Y_WEBGL,M.flipY),t.pixelStorei(i.UNPACK_PREMULTIPLY_ALPHA_WEBGL,M.premultiplyAlpha),t.pixelStorei(i.UNPACK_COLORSPACE_CONVERSION_WEBGL,Ve)}t.pixelStorei(i.UNPACK_ALIGNMENT,M.unpackAlignment);let $=y(M.image,!1,s.maxTextureSize);$=Ie(M,$);let de=r.convert(M.format,M.colorSpace),D=r.convert(M.type),Q=w(M.internalFormat,de,D,M.normalized,M.colorSpace,M.isVideoTexture);tt(ne,M);let K,fe=M.mipmaps,le=M.isVideoTexture!==!0,he=ue.__version===void 0||ee===!0,Pe=ce.dataReady,Ge=S(M,$);if(M.isDepthTexture)Q=v(M.format===vn,M.type),he&&(le?t.texStorage2D(i.TEXTURE_2D,1,Q,$.width,$.height):t.texImage2D(i.TEXTURE_2D,0,Q,$.width,$.height,0,de,D,null));else if(M.isDataTexture)if(fe.length>0){le&&he&&t.texStorage2D(i.TEXTURE_2D,Ge,Q,fe[0].width,fe[0].height);for(let re=0,Le=fe.length;re<Le;re++)K=fe[re],le?Pe&&t.texSubImage2D(i.TEXTURE_2D,re,0,0,K.width,K.height,de,D,K.data):t.texImage2D(i.TEXTURE_2D,re,Q,K.width,K.height,0,de,D,K.data);M.generateMipmaps=!1}else le?(he&&t.texStorage2D(i.TEXTURE_2D,Ge,Q,$.width,$.height),Pe&&At(M,$,de,D)):t.texImage2D(i.TEXTURE_2D,0,Q,$.width,$.height,0,de,D,$.data);else if(M.isCompressedTexture)if(M.isCompressedArrayTexture){le&&he&&t.texStorage3D(i.TEXTURE_2D_ARRAY,Ge,Q,fe[0].width,fe[0].height,$.depth);for(let re=0,Le=fe.length;re<Le;re++)if(K=fe[re],M.format!==Ci)if(de!==null)if(le){if(Pe)if(M.layerUpdates.size>0){let Ve=Ac(K.width,K.height,M.format,M.type);for(let _e of M.layerUpdates){let ft=K.data.subarray(_e*Ve/K.data.BYTES_PER_ELEMENT,(_e+1)*Ve/K.data.BYTES_PER_ELEMENT);t.compressedTexSubImage3D(i.TEXTURE_2D_ARRAY,re,0,0,_e,K.width,K.height,1,de,ft)}}else t.compressedTexSubImage3D(i.TEXTURE_2D_ARRAY,re,0,0,0,K.width,K.height,$.depth,de,K.data)}else t.compressedTexImage3D(i.TEXTURE_2D_ARRAY,re,Q,K.width,K.height,$.depth,0,K.data,0,0);else Ue("WebGLRenderer: Attempt to load unsupported compressed texture format in .uploadTexture()");else le?Pe&&t.texSubImage3D(i.TEXTURE_2D_ARRAY,re,0,0,0,K.width,K.height,$.depth,de,D,K.data):t.texImage3D(i.TEXTURE_2D_ARRAY,re,Q,K.width,K.height,$.depth,0,de,D,K.data);M.layerUpdates.size>0&&M.clearLayerUpdates()}else{le&&he&&t.texStorage2D(i.TEXTURE_2D,Ge,Q,fe[0].width,fe[0].height);for(let re=0,Le=fe.length;re<Le;re++)K=fe[re],M.format!==Ci?de!==null?le?Pe&&t.compressedTexSubImage2D(i.TEXTURE_2D,re,0,0,K.width,K.height,de,K.data):t.compressedTexImage2D(i.TEXTURE_2D,re,Q,K.width,K.height,0,K.data):Ue("WebGLRenderer: Attempt to load unsupported compressed texture format in .uploadTexture()"):le?Pe&&t.texSubImage2D(i.TEXTURE_2D,re,0,0,K.width,K.height,de,D,K.data):t.texImage2D(i.TEXTURE_2D,re,Q,K.width,K.height,0,de,D,K.data)}else if(M.isDataArrayTexture)if(le){if(he&&t.texStorage3D(i.TEXTURE_2D_ARRAY,Ge,Q,$.width,$.height,$.depth),Pe)if(M.layerUpdates.size>0){let re=Ac($.width,$.height,M.format,M.type);for(let Le of M.layerUpdates){let Ve=$.data.subarray(Le*re/$.data.BYTES_PER_ELEMENT,(Le+1)*re/$.data.BYTES_PER_ELEMENT);t.texSubImage3D(i.TEXTURE_2D_ARRAY,0,0,0,Le,$.width,$.height,1,de,D,Ve)}M.clearLayerUpdates()}else t.texSubImage3D(i.TEXTURE_2D_ARRAY,0,0,0,0,$.width,$.height,$.depth,de,D,$.data)}else t.texImage3D(i.TEXTURE_2D_ARRAY,0,Q,$.width,$.height,$.depth,0,de,D,$.data);else if(M.isData3DTexture)le?(he&&t.texStorage3D(i.TEXTURE_3D,Ge,Q,$.width,$.height,$.depth),Pe&&t.texSubImage3D(i.TEXTURE_3D,0,0,0,0,$.width,$.height,$.depth,de,D,$.data)):t.texImage3D(i.TEXTURE_3D,0,Q,$.width,$.height,$.depth,0,de,D,$.data);else if(M.isFramebufferTexture){if(he)if(le)t.texStorage2D(i.TEXTURE_2D,Ge,Q,$.width,$.height);else{let re=$.width,Le=$.height;for(let Ve=0;Ve<Ge;Ve++)t.texImage2D(i.TEXTURE_2D,Ve,Q,re,Le,0,de,D,null),re>>=1,Le>>=1}}else if(M.isHTMLTexture){if("texElementImage2D"in i){let re=i.canvas;if(re.hasAttribute("layoutsubtree")||re.setAttribute("layoutsubtree","true"),$.parentNode!==re){re.appendChild($),d.add(M),re.onpaint=Le=>{let Ve=Le.changedElements;for(let _e of d)Ve.includes(_e.image)&&(_e.needsUpdate=!0)},re.requestPaint();return}if(i.texElementImage2D.length===3)i.texElementImage2D(i.TEXTURE_2D,i.RGBA8,$);else{let Ve=i.RGBA,_e=i.RGBA,ft=i.UNSIGNED_BYTE;i.texElementImage2D(i.TEXTURE_2D,0,Ve,_e,ft,$)}i.texParameteri(i.TEXTURE_2D,i.TEXTURE_MIN_FILTER,i.LINEAR),i.texParameteri(i.TEXTURE_2D,i.TEXTURE_WRAP_S,i.CLAMP_TO_EDGE),i.texParameteri(i.TEXTURE_2D,i.TEXTURE_WRAP_T,i.CLAMP_TO_EDGE)}}else if(fe.length>0){if(le&&he){let re=Ne(fe[0]);t.texStorage2D(i.TEXTURE_2D,Ge,Q,re.width,re.height)}for(let re=0,Le=fe.length;re<Le;re++)K=fe[re],le?Pe&&t.texSubImage2D(i.TEXTURE_2D,re,0,0,de,D,K):t.texImage2D(i.TEXTURE_2D,re,Q,de,D,K);M.generateMipmaps=!1}else if(le){if(he){let re=Ne($);t.texStorage2D(i.TEXTURE_2D,Ge,Q,re.width,re.height)}Pe&&t.texSubImage2D(i.TEXTURE_2D,0,0,0,de,D,$)}else t.texImage2D(i.TEXTURE_2D,0,Q,de,D,$);E(M)&&M.mipmapsAutoUpdate===!0&&_(ne),ue.__version=ce.version,M.onUpdate&&M.onUpdate(M)}A.__version=M.version}function jt(A,M,B){if(M.image.length!==6)return;let ne=ct(A,M),ee=M.source;t.bindTexture(i.TEXTURE_CUBE_MAP,A.__webglTexture,i.TEXTURE0+B);let ce=n.get(ee);if(ee.version!==ce.__version||ne===!0){t.activeTexture(i.TEXTURE0+B);let ue=Ye.getPrimaries(Ye.workingColorSpace),j=M.colorSpace===fi?null:Ye.getPrimaries(M.colorSpace),$=M.colorSpace===fi||ue===j?i.NONE:i.BROWSER_DEFAULT_WEBGL;t.pixelStorei(i.UNPACK_FLIP_Y_WEBGL,M.flipY),t.pixelStorei(i.UNPACK_PREMULTIPLY_ALPHA_WEBGL,M.premultiplyAlpha),t.pixelStorei(i.UNPACK_ALIGNMENT,M.unpackAlignment),t.pixelStorei(i.UNPACK_COLORSPACE_CONVERSION_WEBGL,$);let de=M.isCompressedTexture||M.image[0].isCompressedTexture,D=M.image[0]&&M.image[0].isDataTexture,Q=[];for(let _e=0;_e<6;_e++)!de&&!D?Q[_e]=y(M.image[_e],!0,s.maxCubemapSize):Q[_e]=D?M.image[_e].image:M.image[_e],Q[_e]=Ie(M,Q[_e]);let K=Q[0],fe=r.convert(M.format,M.colorSpace),le=r.convert(M.type),he=w(M.internalFormat,fe,le,M.normalized,M.colorSpace),Pe=M.isVideoTexture!==!0,Ge=ce.__version===void 0||ne===!0,re=ee.dataReady,Le=S(M,K);tt(i.TEXTURE_CUBE_MAP,M);let Ve;if(M.isDepthTexture){if(he=v(M.format===vn,M.type),Ge)if(Pe)t.texStorage2D(i.TEXTURE_CUBE_MAP,1,he,K.width,K.height);else for(let _e=0;_e<6;_e++)t.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,he,K.width,K.height,0,fe,le,null)}else if(de){Pe&&Ge&&t.texStorage2D(i.TEXTURE_CUBE_MAP,Le,he,K.width,K.height);for(let _e=0;_e<6;_e++){Ve=Q[_e].mipmaps;for(let ft=0;ft<Ve.length;ft++){let Ot=Ve[ft];M.format!==Ci?fe!==null?Pe?re&&t.compressedTexSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft,0,0,Ot.width,Ot.height,fe,Ot.data):t.compressedTexImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft,he,Ot.width,Ot.height,0,Ot.data):Ue("WebGLRenderer: Attempt to load unsupported compressed texture format in .setTextureCube()"):Pe?re&&t.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft,0,0,Ot.width,Ot.height,fe,le,Ot.data):t.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft,he,Ot.width,Ot.height,0,fe,le,Ot.data)}}}else{if(Ve=M.mipmaps,Pe&&Ge){Ve.length>0&&Le++;let _e=Ne(Q[0]);t.texStorage2D(i.TEXTURE_CUBE_MAP,Le,he,_e.width,_e.height)}for(let _e=0;_e<6;_e++)if(D){Pe?re&&t.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,0,0,Q[_e].width,Q[_e].height,fe,le,Q[_e].data):t.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,he,Q[_e].width,Q[_e].height,0,fe,le,Q[_e].data);for(let ft=0;ft<Ve.length;ft++){let _n=Ve[ft].image[_e].image;Pe?re&&t.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft+1,0,0,_n.width,_n.height,fe,le,_n.data):t.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft+1,he,_n.width,_n.height,0,fe,le,_n.data)}}else{Pe?re&&t.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,0,0,fe,le,Q[_e]):t.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,0,he,fe,le,Q[_e]);for(let ft=0;ft<Ve.length;ft++){let Ot=Ve[ft];Pe?re&&t.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft+1,0,0,fe,le,Ot.image[_e]):t.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+_e,ft+1,he,fe,le,Ot.image[_e])}}}E(M)&&M.mipmapsAutoUpdate===!0&&_(i.TEXTURE_CUBE_MAP),ce.__version=ee.version,M.onUpdate&&M.onUpdate(M)}A.__version=M.version}function xt(A,M,B,ne,ee,ce){let ue=r.convert(B.format,B.colorSpace),j=r.convert(B.type),$=w(B.internalFormat,ue,j,B.normalized,B.colorSpace),de=n.get(M),D=n.get(B);if(D.__renderTarget=M,!de.__hasExternalTextures){let Q=Math.max(1,M.width>>ce),K=Math.max(1,M.height>>ce);ee===i.TEXTURE_3D||ee===i.TEXTURE_2D_ARRAY?t.texImage3D(ee,ce,$,Q,K,M.depth,0,ue,j,null):t.texImage2D(ee,ce,$,Q,K,0,ue,j,null)}t.bindFramebuffer(i.FRAMEBUFFER,A),pe(M)?a.framebufferTexture2DMultisampleEXT(i.FRAMEBUFFER,ne,ee,D.__webglTexture,0,ot(M)):(ee===i.TEXTURE_2D||ee>=i.TEXTURE_CUBE_MAP_POSITIVE_X&&ee<=i.TEXTURE_CUBE_MAP_NEGATIVE_Z)&&i.framebufferTexture2D(i.FRAMEBUFFER,ne,ee,D.__webglTexture,ce),t.bindFramebuffer(i.FRAMEBUFFER,null)}function Di(A,M,B){if(i.bindRenderbuffer(i.RENDERBUFFER,A),M.depthBuffer){let ne=M.depthTexture,ee=ne&&ne.isDepthTexture?ne.type:null,ce=v(M.stencilBuffer,ee),ue=M.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT;pe(M)?a.renderbufferStorageMultisampleEXT(i.RENDERBUFFER,ot(M),ce,M.width,M.height):B?i.renderbufferStorageMultisample(i.RENDERBUFFER,ot(M),ce,M.width,M.height):i.renderbufferStorage(i.RENDERBUFFER,ce,M.width,M.height),i.framebufferRenderbuffer(i.FRAMEBUFFER,ue,i.RENDERBUFFER,A)}else{let ne=M.textures;for(let ee=0;ee<ne.length;ee++){let ce=ne[ee],ue=r.convert(ce.format,ce.colorSpace),j=r.convert(ce.type),$=w(ce.internalFormat,ue,j,ce.normalized,ce.colorSpace);pe(M)?a.renderbufferStorageMultisampleEXT(i.RENDERBUFFER,ot(M),$,M.width,M.height):B?i.renderbufferStorageMultisample(i.RENDERBUFFER,ot(M),$,M.width,M.height):i.renderbufferStorage(i.RENDERBUFFER,$,M.width,M.height)}}i.bindRenderbuffer(i.RENDERBUFFER,null)}function bt(A,M,B){let ne=M.isWebGLCubeRenderTarget===!0;if(t.bindFramebuffer(i.FRAMEBUFFER,A),!(M.depthTexture&&M.depthTexture.isDepthTexture))throw new Error("THREE.WebGLTextures: renderTarget.depthTexture must be an instance of THREE.DepthTexture.");let ee=n.get(M.depthTexture);ee.__renderTarget=M;let ce=ne?M.depthTexture.image[0]:M.depthTexture.image;(!ee.__webglTexture||ce.width!==M.width||ce.height!==M.height)&&(ce.width=M.width,ce.height=M.height,M.depthTexture.needsUpdate=!0),ne?se(M.depthTexture,0):ae(M.depthTexture,0);let ue=ee.__webglTexture,j=ot(M),$=ne?i.TEXTURE_CUBE_MAP_POSITIVE_X+B:i.TEXTURE_2D,de=M.depthTexture.format===vn?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT;if(M.depthTexture.format===cn)pe(M)?a.framebufferTexture2DMultisampleEXT(i.FRAMEBUFFER,de,$,ue,0,j):i.framebufferTexture2D(i.FRAMEBUFFER,de,$,ue,0);else if(M.depthTexture.format===vn)pe(M)?a.framebufferTexture2DMultisampleEXT(i.FRAMEBUFFER,de,$,ue,0,j):i.framebufferTexture2D(i.FRAMEBUFFER,de,$,ue,0);else throw new Error("THREE.WebGLTextures: Unknown depthTexture format.")}function oi(A){let M=n.get(A),B=A.isWebGLCubeRenderTarget===!0;if(M.__boundDepthTexture!==A.depthTexture){let ne=A.depthTexture;if(M.__depthDisposeCallback&&M.__depthDisposeCallback(),ne){let ee=()=>{delete M.__boundDepthTexture,delete M.__depthDisposeCallback,ne.removeEventListener("dispose",ee)};ne.addEventListener("dispose",ee),M.__depthDisposeCallback=ee}M.__boundDepthTexture=ne}if(A.depthTexture&&!M.__autoAllocateDepthBuffer)if(B)for(let ne=0;ne<6;ne++)bt(M.__webglFramebuffer[ne],A,ne);else A.texture.mipmaps.length>0?bt(M.__webglFramebuffer[0],A,0):bt(M.__webglFramebuffer,A,0);else if(B){M.__webglDepthbuffer=[];for(let ne=0;ne<6;ne++)if(t.bindFramebuffer(i.FRAMEBUFFER,M.__webglFramebuffer[ne]),M.__webglDepthbuffer[ne]===void 0)M.__webglDepthbuffer[ne]=i.createRenderbuffer(),Di(M.__webglDepthbuffer[ne],A,!1);else{let ee=A.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT,ce=M.__webglDepthbuffer[ne];i.bindRenderbuffer(i.RENDERBUFFER,ce),i.framebufferRenderbuffer(i.FRAMEBUFFER,ee,i.RENDERBUFFER,ce)}}else if(A.texture.mipmaps.length>0?t.bindFramebuffer(i.FRAMEBUFFER,M.__webglFramebuffer[0]):t.bindFramebuffer(i.FRAMEBUFFER,M.__webglFramebuffer),M.__webglDepthbuffer===void 0)M.__webglDepthbuffer=i.createRenderbuffer(),Di(M.__webglDepthbuffer,A,!1);else{let ee=A.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT,ce=M.__webglDepthbuffer;i.bindRenderbuffer(i.RENDERBUFFER,ce),i.framebufferRenderbuffer(i.FRAMEBUFFER,ee,i.RENDERBUFFER,ce)}t.bindFramebuffer(i.FRAMEBUFFER,null)}function Dt(A,M,B){let ne=n.get(A);M!==void 0&&xt(ne.__webglFramebuffer,A,A.texture,i.COLOR_ATTACHMENT0,i.TEXTURE_2D,0),B!==void 0&&oi(A)}function ai(A){let M=A.texture,B=n.get(A),ne=n.get(M);A.addEventListener("dispose",F),I(A);let ee=A.textures,ce=A.isWebGLCubeRenderTarget===!0,ue=ee.length>1;if(ue||(ne.__webglTexture===void 0&&(ne.__webglTexture=i.createTexture()),ne.__version=M.version,o.memory.textures++),ce){B.__webglFramebuffer=[];for(let j=0;j<6;j++)if(M.mipmaps.length>0){B.__webglFramebuffer[j]=[];for(let $=0;$<M.mipmaps.length;$++)B.__webglFramebuffer[j][$]=i.createFramebuffer()}else B.__webglFramebuffer[j]=i.createFramebuffer()}else{if(M.mipmaps.length>0){B.__webglFramebuffer=[];for(let j=0;j<M.mipmaps.length;j++)B.__webglFramebuffer[j]=i.createFramebuffer()}else B.__webglFramebuffer=i.createFramebuffer();if(ue)for(let j=0,$=ee.length;j<$;j++){let de=n.get(ee[j]);de.__webglTexture===void 0&&(de.__webglTexture=i.createTexture(),o.memory.textures++)}if(A.samples>0&&pe(A)===!1){B.__webglMultisampledFramebuffer=i.createFramebuffer(),B.__webglColorRenderbuffer=[],t.bindFramebuffer(i.FRAMEBUFFER,B.__webglMultisampledFramebuffer);for(let j=0;j<ee.length;j++){let $=ee[j];B.__webglColorRenderbuffer[j]=i.createRenderbuffer(),i.bindRenderbuffer(i.RENDERBUFFER,B.__webglColorRenderbuffer[j]);let de=r.convert($.format,$.colorSpace),D=r.convert($.type),Q=w($.internalFormat,de,D,$.normalized,$.colorSpace,A.isXRRenderTarget===!0),K=ot(A);i.renderbufferStorageMultisample(i.RENDERBUFFER,K,Q,A.width,A.height),i.framebufferRenderbuffer(i.FRAMEBUFFER,i.COLOR_ATTACHMENT0+j,i.RENDERBUFFER,B.__webglColorRenderbuffer[j])}i.bindRenderbuffer(i.RENDERBUFFER,null),A.depthBuffer&&(B.__webglDepthRenderbuffer=i.createRenderbuffer(),Di(B.__webglDepthRenderbuffer,A,!0)),t.bindFramebuffer(i.FRAMEBUFFER,null)}}if(ce){t.bindTexture(i.TEXTURE_CUBE_MAP,ne.__webglTexture),tt(i.TEXTURE_CUBE_MAP,M);for(let j=0;j<6;j++)if(M.mipmaps.length>0)for(let $=0;$<M.mipmaps.length;$++)xt(B.__webglFramebuffer[j][$],A,M,i.COLOR_ATTACHMENT0,i.TEXTURE_CUBE_MAP_POSITIVE_X+j,$);else xt(B.__webglFramebuffer[j],A,M,i.COLOR_ATTACHMENT0,i.TEXTURE_CUBE_MAP_POSITIVE_X+j,0);E(M)?_(i.TEXTURE_CUBE_MAP):M.mipmaps.length>0&&i.texParameteri(i.TEXTURE_CUBE_MAP,i.TEXTURE_MAX_LEVEL,M.mipmaps.length-1),t.unbindTexture()}else if(ue){for(let j=0,$=ee.length;j<$;j++){let de=ee[j],D=n.get(de),Q=i.TEXTURE_2D;(A.isWebGL3DRenderTarget||A.isWebGLArrayRenderTarget)&&(Q=A.isWebGL3DRenderTarget?i.TEXTURE_3D:i.TEXTURE_2D_ARRAY),t.bindTexture(Q,D.__webglTexture),tt(Q,de),xt(B.__webglFramebuffer,A,de,i.COLOR_ATTACHMENT0+j,Q,0),E(de)&&_(Q)}t.unbindTexture()}else{let j=i.TEXTURE_2D;if((A.isWebGL3DRenderTarget||A.isWebGLArrayRenderTarget)&&(j=A.isWebGL3DRenderTarget?i.TEXTURE_3D:i.TEXTURE_2D_ARRAY),t.bindTexture(j,ne.__webglTexture),tt(j,M),M.mipmaps.length>0)for(let $=0;$<M.mipmaps.length;$++)xt(B.__webglFramebuffer[$],A,M,i.COLOR_ATTACHMENT0,j,$);else xt(B.__webglFramebuffer,A,M,i.COLOR_ATTACHMENT0,j,0);E(M)?_(j):M.mipmaps.length>0&&i.texParameteri(j,i.TEXTURE_MAX_LEVEL,M.mipmaps.length-1),t.unbindTexture()}A.depthBuffer&&oi(A)}function z(A){let M=A.textures;for(let B=0,ne=M.length;B<ne;B++){let ee=M[B];if(E(ee)&&ee.mipmapsAutoUpdate===!0){let ce=T(A),ue=n.get(ee).__webglTexture;t.bindTexture(ce,ue),_(ce),t.unbindTexture()}}}let gi=[];function it(A){if(A.samples>0){if(pe(A)===!1){let M=A.textures,B=A.width,ne=A.height,ee=i.COLOR_BUFFER_BIT,ce=A.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT,ue=n.get(A),j=M.length>1;if(j)for(let de=0;de<M.length;de++)t.bindFramebuffer(i.FRAMEBUFFER,ue.__webglMultisampledFramebuffer),i.framebufferRenderbuffer(i.FRAMEBUFFER,i.COLOR_ATTACHMENT0+de,i.RENDERBUFFER,null),t.bindFramebuffer(i.FRAMEBUFFER,ue.__webglFramebuffer),i.framebufferTexture2D(i.DRAW_FRAMEBUFFER,i.COLOR_ATTACHMENT0+de,i.TEXTURE_2D,null,0);t.bindFramebuffer(i.READ_FRAMEBUFFER,ue.__webglMultisampledFramebuffer),A.texture.mipmaps.length>0?t.bindFramebuffer(i.DRAW_FRAMEBUFFER,ue.__webglFramebuffer[0]):t.bindFramebuffer(i.DRAW_FRAMEBUFFER,ue.__webglFramebuffer);for(let de=0;de<M.length;de++){if(A.resolveDepthBuffer&&(A.depthBuffer&&(ee|=i.DEPTH_BUFFER_BIT),A.stencilBuffer&&A.resolveStencilBuffer&&(ee|=i.STENCIL_BUFFER_BIT)),j){i.framebufferRenderbuffer(i.READ_FRAMEBUFFER,i.COLOR_ATTACHMENT0,i.RENDERBUFFER,ue.__webglColorRenderbuffer[de]);let D=n.get(M[de]).__webglTexture;i.framebufferTexture2D(i.DRAW_FRAMEBUFFER,i.COLOR_ATTACHMENT0,i.TEXTURE_2D,D,0)}i.blitFramebuffer(0,0,B,ne,0,0,B,ne,ee,i.NEAREST),l===!0&&(gi.length=0,gi.push(i.COLOR_ATTACHMENT0+de),A.depthBuffer&&A.storeMultisampledDepthBuffer===!1&&gi.push(ce),i.invalidateFramebuffer(i.READ_FRAMEBUFFER,gi))}if(t.bindFramebuffer(i.READ_FRAMEBUFFER,null),t.bindFramebuffer(i.DRAW_FRAMEBUFFER,null),j)for(let de=0;de<M.length;de++){t.bindFramebuffer(i.FRAMEBUFFER,ue.__webglMultisampledFramebuffer),i.framebufferRenderbuffer(i.FRAMEBUFFER,i.COLOR_ATTACHMENT0+de,i.RENDERBUFFER,ue.__webglColorRenderbuffer[de]);let D=n.get(M[de]).__webglTexture;t.bindFramebuffer(i.FRAMEBUFFER,ue.__webglFramebuffer),i.framebufferTexture2D(i.DRAW_FRAMEBUFFER,i.COLOR_ATTACHMENT0+de,i.TEXTURE_2D,D,0)}t.bindFramebuffer(i.DRAW_FRAMEBUFFER,ue.__webglMultisampledFramebuffer)}else if(A.depthBuffer&&A.storeMultisampledDepthBuffer===!1&&l){let M=A.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT;i.invalidateFramebuffer(i.DRAW_FRAMEBUFFER,[M])}}}function ot(A){return Math.min(s.maxSamples,A.samples)}function pe(A){let M=n.get(A);return A.samples>0&&e.has("WEBGL_multisampled_render_to_texture")===!0&&M.__useRenderToTexture!==!1}function yt(A){let M=o.render.frame;h.get(A)!==M&&(h.set(A,M),A.update())}function Ie(A,M){let B=A.colorSpace,ne=A.format,ee=A.type;return A.isCompressedTexture===!0||A.isVideoTexture===!0||B!==gr&&B!==fi&&(Ye.getTransfer(B)===st?(ne!==Ci||ee!==ii)&&Ue("WebGLTextures: sRGB encoded textures have to use RGBAFormat and UnsignedByteType."):Fe("WebGLTextures: Unsupported texture color space:",B)),M}function Ne(A){return typeof HTMLImageElement<"u"&&A instanceof HTMLImageElement?(c.width=A.naturalWidth||A.width,c.height=A.naturalHeight||A.height):typeof VideoFrame<"u"&&A instanceof VideoFrame?(c.width=A.displayWidth,c.height=A.displayHeight):(c.width=A.width,c.height=A.height),c}this.allocateTextureUnit=Re,this.resetTextureUnits=J,this.getTextureUnits=ie,this.setTextureUnits=Se,this.setTexture2D=ae,this.setTexture2DArray=xe,this.setTexture3D=ye,this.setTextureCube=se,this.rebindTextures=Dt,this.setupRenderTarget=ai,this.updateRenderTargetMipmap=z,this.updateMultisampleRenderTarget=it,this.setupDepthRenderbuffer=oi,this.setupFrameBufferTexture=xt,this.useMultisampledRTT=pe,this.dispose=k}function hM(i,e){function t(n,s=fi){let r,o=Ye.getTransfer(s);if(n===ii)return i.UNSIGNED_BYTE;if(n===va)return i.UNSIGNED_SHORT_4_4_4_4;if(n===xa)return i.UNSIGNED_SHORT_5_5_5_1;if(n===uc)return i.UNSIGNED_INT_5_9_9_9_REV;if(n===dc)return i.UNSIGNED_INT_10F_11F_11F_REV;if(n===cc)return i.BYTE;if(n===hc)return i.SHORT;if(n===$s)return i.UNSIGNED_SHORT;if(n===ga)return i.INT;if(n===Gi)return i.UNSIGNED_INT;if(n===Wi)return i.FLOAT;if(n===Ut)return i.HALF_FLOAT;if(n===fc)return i.ALPHA;if(n===pc)return i.RGB;if(n===Ci)return i.RGBA;if(n===cn)return i.DEPTH_COMPONENT;if(n===vn)return i.DEPTH_STENCIL;if(n===Wr)return i.RED;if(n===ya)return i.RED_INTEGER;if(n===Hn)return i.RG;if(n===_a)return i.RG_INTEGER;if(n===Ma)return i.RGBA_INTEGER;if(n===Xr||n===qr||n===Yr||n===Zr)if(o===st)if(r=e.get("WEBGL_compressed_texture_s3tc_srgb"),r!==null){if(n===Xr)return r.COMPRESSED_SRGB_S3TC_DXT1_EXT;if(n===qr)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT;if(n===Yr)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT;if(n===Zr)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT}else return null;else if(r=e.get("WEBGL_compressed_texture_s3tc"),r!==null){if(n===Xr)return r.COMPRESSED_RGB_S3TC_DXT1_EXT;if(n===qr)return r.COMPRESSED_RGBA_S3TC_DXT1_EXT;if(n===Yr)return r.COMPRESSED_RGBA_S3TC_DXT3_EXT;if(n===Zr)return r.COMPRESSED_RGBA_S3TC_DXT5_EXT}else return null;if(n===Sa||n===ba||n===wa||n===Ta)if(r=e.get("WEBGL_compressed_texture_pvrtc"),r!==null){if(n===Sa)return r.COMPRESSED_RGB_PVRTC_4BPPV1_IMG;if(n===ba)return r.COMPRESSED_RGB_PVRTC_2BPPV1_IMG;if(n===wa)return r.COMPRESSED_RGBA_PVRTC_4BPPV1_IMG;if(n===Ta)return r.COMPRESSED_RGBA_PVRTC_2BPPV1_IMG}else return null;if(n===Ea||n===Aa||n===Ca||n===Ra||n===Pa||n===Kr||n===Ia)if(r=e.get("WEBGL_compressed_texture_etc"),r!==null){if(n===Ea||n===Aa)return o===st?r.COMPRESSED_SRGB8_ETC2:r.COMPRESSED_RGB8_ETC2;if(n===Ca)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ETC2_EAC:r.COMPRESSED_RGBA8_ETC2_EAC;if(n===Ra)return r.COMPRESSED_R11_EAC;if(n===Pa)return r.COMPRESSED_SIGNED_R11_EAC;if(n===Kr)return r.COMPRESSED_RG11_EAC;if(n===Ia)return r.COMPRESSED_SIGNED_RG11_EAC}else return null;if(n===Da||n===La||n===Ua||n===Na||n===Fa||n===ka||n===za||n===Oa||n===Ba||n===Ha||n===Va||n===Ga||n===Wa||n===Xa)if(r=e.get("WEBGL_compressed_texture_astc"),r!==null){if(n===Da)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR:r.COMPRESSED_RGBA_ASTC_4x4_KHR;if(n===La)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR:r.COMPRESSED_RGBA_ASTC_5x4_KHR;if(n===Ua)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR:r.COMPRESSED_RGBA_ASTC_5x5_KHR;if(n===Na)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR:r.COMPRESSED_RGBA_ASTC_6x5_KHR;if(n===Fa)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR:r.COMPRESSED_RGBA_ASTC_6x6_KHR;if(n===ka)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR:r.COMPRESSED_RGBA_ASTC_8x5_KHR;if(n===za)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR:r.COMPRESSED_RGBA_ASTC_8x6_KHR;if(n===Oa)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR:r.COMPRESSED_RGBA_ASTC_8x8_KHR;if(n===Ba)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR:r.COMPRESSED_RGBA_ASTC_10x5_KHR;if(n===Ha)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR:r.COMPRESSED_RGBA_ASTC_10x6_KHR;if(n===Va)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR:r.COMPRESSED_RGBA_ASTC_10x8_KHR;if(n===Ga)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR:r.COMPRESSED_RGBA_ASTC_10x10_KHR;if(n===Wa)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR:r.COMPRESSED_RGBA_ASTC_12x10_KHR;if(n===Xa)return o===st?r.COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR:r.COMPRESSED_RGBA_ASTC_12x12_KHR}else return null;if(n===qa||n===Ya||n===Za)if(r=e.get("EXT_texture_compression_bptc"),r!==null){if(n===qa)return o===st?r.COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT:r.COMPRESSED_RGBA_BPTC_UNORM_EXT;if(n===Ya)return r.COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT;if(n===Za)return r.COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT}else return null;if(n===Ka||n===ja||n===jr||n===$a)if(r=e.get("EXT_texture_compression_rgtc"),r!==null){if(n===Ka)return r.COMPRESSED_RED_RGTC1_EXT;if(n===ja)return r.COMPRESSED_SIGNED_RED_RGTC1_EXT;if(n===jr)return r.COMPRESSED_RED_GREEN_RGTC2_EXT;if(n===$a)return r.COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT}else return null;return n===us?i.UNSIGNED_INT_24_8:i[n]!==void 0?i[n]:null}return{convert:t}}var uM=`
void main() {

	gl_Position = vec4( position, 1.0 );

}`,dM=`
uniform sampler2DArray depthColor;
uniform float depthWidth;
uniform float depthHeight;

void main() {

	vec2 coord = vec2( gl_FragCoord.x / depthWidth, gl_FragCoord.y / depthHeight );

	if ( coord.x >= 1.0 ) {

		gl_FragDepth = texture( depthColor, vec3( coord.x - 1.0, coord.y, 1 ) ).r;

	} else {

		gl_FragDepth = texture( depthColor, vec3( coord.x, coord.y, 0 ) ).r;

	}

}`,Fc=class{constructor(){this.texture=null,this.mesh=null,this.depthNear=0,this.depthFar=0}init(e,t){if(this.texture===null){let n=new Tr(e.texture);(e.depthNear!==t.depthNear||e.depthFar!==t.depthFar)&&(this.depthNear=e.depthNear,this.depthFar=e.depthFar),this.texture=n}}getMesh(e){if(this.texture!==null&&this.mesh===null){let t=e.cameras[0].viewport,n=new ve({vertexShader:uM,fragmentShader:dM,uniforms:{depthColor:{value:this.texture},depthWidth:{value:t.z},depthHeight:{value:t.w}}});this.mesh=new Xe(new Tt(20,20),n)}return this.mesh}reset(){this.texture=null,this.mesh=null}getDepthTexture(){return this.texture}},kc=class extends Hi{constructor(e,t){super();let n=this,s=null,r=1,o=null,a="local-floor",l=1,c=null,h=null,d=null,u=null,f=null,g=null,x=typeof XRWebGLBinding<"u",m=new Fc,p={},y=t.getContextAttributes(),E=null,_=null,T=[],w=[],v=new oe,S=null,I=null,R=new ti;R.viewport=new vt;let U=new ti;U.viewport=new vt;let F=[R,U],O=new ua,C=null,k=null;this.cameraAutoUpdate=!0,this.enabled=!1,this.isPresenting=!1,this.getController=function(Z){let ae=T[Z];return ae===void 0&&(ae=new Os,T[Z]=ae),ae.getTargetRaySpace()},this.getControllerGrip=function(Z){let ae=T[Z];return ae===void 0&&(ae=new Os,T[Z]=ae),ae.getGripSpace()},this.getHand=function(Z){let ae=T[Z];return ae===void 0&&(ae=new Os,T[Z]=ae),ae.getHandSpace()};function X(Z){let ae=w.indexOf(Z.inputSource);if(ae===-1)return;let xe=T[ae];xe!==void 0&&(xe.update(Z.inputSource,Z.frame,c||o),xe.dispatchEvent({type:Z.type,data:Z.inputSource}))}function H(){s.removeEventListener("select",X),s.removeEventListener("selectstart",X),s.removeEventListener("selectend",X),s.removeEventListener("squeeze",X),s.removeEventListener("squeezestart",X),s.removeEventListener("squeezeend",X),s.removeEventListener("end",H),s.removeEventListener("inputsourceschange",te);for(let Z=0;Z<T.length;Z++){let ae=w[Z];ae!==null&&(w[Z]=null,T[Z].disconnect(ae))}C=null,k=null,m.reset();for(let Z in p)delete p[Z];if(e.setRenderTarget(E),f=null,u=null,d=null,s=null,_=null,Re.stop(),n.isPresenting=!1,e.setPixelRatio(S),e.setSize(v.width,v.height,!1),I!==null){let Z=I.camera;Z.fov=I.fov,Z.zoom=I.zoom,Z.updateProjectionMatrix(),I=null}n.dispatchEvent({type:"sessionend"})}this.setFramebufferScaleFactor=function(Z){r=Z,n.isPresenting===!0&&Ue("WebXRManager: Cannot change framebuffer scale while presenting.")},this.setReferenceSpaceType=function(Z){a=Z,n.isPresenting===!0&&Ue("WebXRManager: Cannot change reference space type while presenting.")},this.getReferenceSpace=function(){return c||o},this.setReferenceSpace=function(Z){c=Z},this.getBaseLayer=function(){return u!==null?u:f},this.getBinding=function(){return d===null&&x&&(d=new XRWebGLBinding(s,t)),d},this.getFrame=function(){return g},this.getSession=function(){return s},this.setSession=async function(Z){if(s=Z,s!==null){if(E=e.getRenderTarget(),s.addEventListener("select",X),s.addEventListener("selectstart",X),s.addEventListener("selectend",X),s.addEventListener("squeeze",X),s.addEventListener("squeezestart",X),s.addEventListener("squeezeend",X),s.addEventListener("end",H),s.addEventListener("inputsourceschange",te),y.xrCompatible!==!0&&await t.makeXRCompatible(),S=e.getPixelRatio(),e.getSize(v),x&&"createProjectionLayer"in XRWebGLBinding.prototype){let xe=null,ye=null,se=null;y.depth&&(se=y.stencil?t.DEPTH24_STENCIL8:t.DEPTH_COMPONENT24,xe=y.stencil?vn:cn,ye=y.stencil?us:Gi);let we={colorFormat:t.RGBA8,depthFormat:se,scaleFactor:r};d=this.getBinding(),u=d.createProjectionLayer(we),s.updateRenderState({layers:[u]}),e.setPixelRatio(1),e.setSize(u.textureWidth,u.textureHeight,!1),_=new wt(u.textureWidth,u.textureHeight,{format:Ci,type:ii,depthTexture:new pn(u.textureWidth,u.textureHeight,ye,void 0,void 0,void 0,void 0,void 0,void 0,xe),stencilBuffer:y.stencil,colorSpace:e.outputColorSpace,samples:y.antialias?4:0,resolveDepthBuffer:u.ignoreDepthValues===!1,resolveStencilBuffer:u.ignoreDepthValues===!1,storeMultisampledDepthBuffer:u.ignoreDepthValues===!1,storeMultisampledStencilBuffer:u.ignoreDepthValues===!1})}else{let xe={antialias:y.antialias,alpha:!0,depth:y.depth,stencil:y.stencil,framebufferScaleFactor:r};f=new XRWebGLLayer(s,t,xe),s.updateRenderState({baseLayer:f}),e.setPixelRatio(1),e.setSize(f.framebufferWidth,f.framebufferHeight,!1),_=new wt(f.framebufferWidth,f.framebufferHeight,{format:Ci,type:ii,colorSpace:e.outputColorSpace,stencilBuffer:y.stencil,resolveDepthBuffer:f.ignoreDepthValues===!1,resolveStencilBuffer:f.ignoreDepthValues===!1,storeMultisampledDepthBuffer:f.ignoreDepthValues===!1,storeMultisampledStencilBuffer:f.ignoreDepthValues===!1})}_.isXRRenderTarget=!0,this.setFoveation(l),c=null,o=await s.requestReferenceSpace(a),Re.setContext(s),Re.start(),n.isPresenting=!0,n.dispatchEvent({type:"sessionstart"})}},this.getEnvironmentBlendMode=function(){if(s!==null)return s.environmentBlendMode},this.getDepthTexture=function(){return m.getDepthTexture()};function te(Z){for(let ae=0;ae<Z.removed.length;ae++){let xe=Z.removed[ae],ye=w.indexOf(xe);ye>=0&&(w[ye]=null,T[ye].disconnect(xe))}for(let ae=0;ae<Z.added.length;ae++){let xe=Z.added[ae],ye=w.indexOf(xe);if(ye===-1){for(let we=0;we<T.length;we++)if(we>=w.length){w.push(xe),ye=we;break}else if(w[we]===null){w[we]=xe,ye=we;break}if(ye===-1)break}let se=T[ye];se&&se.connect(xe)}}function q(Z,ae){ae===null?Z.matrixWorld.copy(Z.matrix):Z.matrixWorld.multiplyMatrices(ae.matrixWorld,Z.matrix),Z.matrixWorldInverse.copy(Z.matrixWorld).invert()}this.updateCamera=function(Z){if(s===null)return;let ae=Z.near,xe=Z.far;m.texture!==null&&(m.depthNear>0&&(ae=m.depthNear),m.depthFar>0&&(xe=m.depthFar)),O.near=U.near=R.near=ae,O.far=U.far=R.far=xe,(C!==O.near||k!==O.far)&&(s.updateRenderState({depthNear:O.near,depthFar:O.far}),C=O.near,k=O.far),O.layers.mask=Z.layers.mask|6,R.layers.mask=O.layers.mask&-5,U.layers.mask=O.layers.mask&-3;let ye=Z.parent,se=O.cameras;q(O,ye);for(let we=0;we<se.length;we++)q(se[we],ye);O.projectionMatrix.copy(R.projectionMatrix),O.projectionMatrixInverse.copy(R.projectionMatrixInverse),I===null&&Z.isPerspectiveCamera&&(I={camera:Z,fov:Z.fov,zoom:Z.zoom}),J(Z,O,ye)};function J(Z,ae,xe){xe===null?Z.matrix.copy(ae.matrixWorld):(Z.matrix.copy(xe.matrixWorld),Z.matrix.invert(),Z.matrix.multiply(ae.matrixWorld)),Z.matrix.decompose(Z.position,Z.quaternion,Z.scale),Z.updateMatrixWorld(!0),Z.projectionMatrix.copy(ae.projectionMatrix),Z.projectionMatrixInverse.copy(ae.projectionMatrixInverse),Z.isPerspectiveCamera&&(Z.fov=Fs*2*Math.atan(1/Z.projectionMatrix.elements[5]),Z.zoom=1)}this.getCamera=function(){return O},this.getFoveation=function(){if(!(u===null&&f===null))return l},this.setFoveation=function(Z){l=Z,u!==null&&(u.fixedFoveation=Z),f!==null&&f.fixedFoveation!==void 0&&(f.fixedFoveation=Z)},this.hasDepthSensing=function(){return m.texture!==null},this.getDepthSensingMesh=function(){return m.getMesh(O)},this.getCameraTexture=function(Z){return p[Z]};let ie=null;function Se(Z,ae){if(h=ae.getViewerPose(c||o),g=ae,h!==null){let xe=h.views;f!==null&&(e.setRenderTargetFramebuffer(_,f.framebuffer),e.setRenderTarget(_));let ye=!1;xe.length!==O.cameras.length&&(O.cameras.length=0,ye=!0);for(let De=0;De<xe.length;De++){let tt=xe[De],ct=null;if(f!==null)ct=f.getViewport(tt);else{let At=d.getViewSubImage(u,tt);ct=At.viewport,De===0&&(e.setRenderTargetTextures(_,At.colorTexture,At.depthStencilTexture),e.setRenderTarget(_))}let qe=F[De];qe===void 0&&(qe=new ti,qe.layers.enable(De),qe.viewport=new vt,F[De]=qe),qe.matrix.fromArray(tt.transform.matrix),qe.matrix.decompose(qe.position,qe.quaternion,qe.scale),qe.projectionMatrix.fromArray(tt.projectionMatrix),qe.projectionMatrixInverse.copy(qe.projectionMatrix).invert(),qe.viewport.set(ct.x,ct.y,ct.width,ct.height),De===0&&(O.matrix.copy(qe.matrix),O.matrix.decompose(O.position,O.quaternion,O.scale)),ye===!0&&O.cameras.push(qe)}let se=s.enabledFeatures;if(se&&se.includes("depth-sensing")&&s.depthUsage=="gpu-optimized"&&x){d=n.getBinding();let De=d.getDepthInformation(xe[0]);De&&De.isValid&&De.texture&&m.init(De,s.renderState)}if(se&&se.includes("camera-access")&&x){e.state.unbindTexture(),d=n.getBinding();for(let De=0;De<xe.length;De++){let tt=xe[De].camera;if(tt){let ct=p[tt];ct||(ct=new Tr,p[tt]=ct);let qe=d.getCameraImage(tt);ct.sourceTexture=qe}}}}for(let xe=0;xe<T.length;xe++){let ye=w[xe],se=T[xe];ye!==null&&se!==void 0&&se.update(ye,ae,c||o)}ie&&ie(Z,ae),ae.detectedPlanes&&n.dispatchEvent({type:"planesdetected",data:ae}),g=null}let Re=new Dd;Re.setAnimationLoop(Se),this.setAnimationLoop=function(Z){ie=Z},this.dispose=function(){}}},fM=new rt,Vd=new ze;Vd.set(-1,0,0,0,1,0,0,0,1);function pM(i,e){function t(m,p){m.matrixAutoUpdate===!0&&m.updateMatrix(),p.value.copy(m.matrix)}function n(m,p){p.color.getRGB(m.fogColor.value,wc(i)),p.isFog?(m.fogNear.value=p.near,m.fogFar.value=p.far):p.isFogExp2&&(m.fogDensity.value=p.density)}function s(m,p,y,E,_){p.isNodeMaterial?p.uniformsNeedUpdate=!1:p.isMeshBasicMaterial?r(m,p):p.isMeshLambertMaterial?(r(m,p),p.envMap&&(m.envMapIntensity.value=p.envMapIntensity)):p.isMeshToonMaterial?(r(m,p),d(m,p)):p.isMeshPhongMaterial?(r(m,p),h(m,p),p.envMap&&(m.envMapIntensity.value=p.envMapIntensity)):p.isMeshStandardMaterial?(r(m,p),u(m,p),p.isMeshPhysicalMaterial&&f(m,p,_)):p.isMeshMatcapMaterial?(r(m,p),g(m,p)):p.isMeshDepthMaterial?r(m,p):p.isMeshDistanceMaterial?(r(m,p),x(m,p)):p.isMeshNormalMaterial?r(m,p):p.isLineBasicMaterial?(o(m,p),p.isLineDashedMaterial&&a(m,p)):p.isPointsMaterial?l(m,p,y,E):p.isSpriteMaterial?c(m,p):p.isShadowMaterial?(m.color.value.copy(p.color),m.opacity.value=p.opacity):p.isShaderMaterial&&(p.uniformsNeedUpdate=!1)}function r(m,p){m.opacity.value=p.opacity,p.color&&m.diffuse.value.copy(p.color),p.emissive&&m.emissive.value.copy(p.emissive).multiplyScalar(p.emissiveIntensity),p.map&&(m.map.value=p.map,t(p.map,m.mapTransform)),p.alphaMap&&(m.alphaMap.value=p.alphaMap,t(p.alphaMap,m.alphaMapTransform)),p.bumpMap&&(m.bumpMap.value=p.bumpMap,t(p.bumpMap,m.bumpMapTransform),m.bumpScale.value=p.bumpScale,p.side===Zt&&(m.bumpScale.value*=-1)),p.normalMap&&(m.normalMap.value=p.normalMap,t(p.normalMap,m.normalMapTransform),m.normalScale.value.copy(p.normalScale),p.side===Zt&&m.normalScale.value.negate()),p.displacementMap&&(m.displacementMap.value=p.displacementMap,t(p.displacementMap,m.displacementMapTransform),m.displacementScale.value=p.displacementScale,m.displacementBias.value=p.displacementBias),p.emissiveMap&&(m.emissiveMap.value=p.emissiveMap,t(p.emissiveMap,m.emissiveMapTransform)),p.specularMap&&(m.specularMap.value=p.specularMap,t(p.specularMap,m.specularMapTransform)),p.alphaTest>0&&(m.alphaTest.value=p.alphaTest);let y=e.get(p),E=y.envMap,_=y.envMapRotation;E&&(m.envMap.value=E,m.envMapRotation.value.setFromMatrix4(fM.makeRotationFromEuler(_)).transpose(),E.isCubeTexture&&E.isRenderTargetTexture===!1&&m.envMapRotation.value.premultiply(Vd),m.reflectivity.value=p.reflectivity,m.ior.value=p.ior,m.refractionRatio.value=p.refractionRatio),p.lightMap&&(m.lightMap.value=p.lightMap,m.lightMapIntensity.value=p.lightMapIntensity,t(p.lightMap,m.lightMapTransform)),p.aoMap&&(m.aoMap.value=p.aoMap,m.aoMapIntensity.value=p.aoMapIntensity,t(p.aoMap,m.aoMapTransform))}function o(m,p){m.diffuse.value.copy(p.color),m.opacity.value=p.opacity,p.map&&(m.map.value=p.map,t(p.map,m.mapTransform))}function a(m,p){m.dashSize.value=p.dashSize,m.totalSize.value=p.dashSize+p.gapSize,m.scale.value=p.scale}function l(m,p,y,E){m.diffuse.value.copy(p.color),m.opacity.value=p.opacity,m.size.value=p.size*y,m.scale.value=E*.5,p.map&&(m.map.value=p.map,t(p.map,m.uvTransform)),p.alphaMap&&(m.alphaMap.value=p.alphaMap,t(p.alphaMap,m.alphaMapTransform)),p.alphaTest>0&&(m.alphaTest.value=p.alphaTest)}function c(m,p){m.diffuse.value.copy(p.color),m.opacity.value=p.opacity,m.rotation.value=p.rotation,p.map&&(m.map.value=p.map,t(p.map,m.mapTransform)),p.alphaMap&&(m.alphaMap.value=p.alphaMap,t(p.alphaMap,m.alphaMapTransform)),p.alphaTest>0&&(m.alphaTest.value=p.alphaTest)}function h(m,p){m.specular.value.copy(p.specular),m.shininess.value=Math.max(p.shininess,1e-4)}function d(m,p){p.gradientMap&&(m.gradientMap.value=p.gradientMap)}function u(m,p){m.metalness.value=p.metalness,p.metalnessMap&&(m.metalnessMap.value=p.metalnessMap,t(p.metalnessMap,m.metalnessMapTransform)),m.roughness.value=p.roughness,p.roughnessMap&&(m.roughnessMap.value=p.roughnessMap,t(p.roughnessMap,m.roughnessMapTransform)),p.envMap&&(m.envMapIntensity.value=p.envMapIntensity)}function f(m,p,y){m.ior.value=p.ior,p.diffuseRoughness>0&&(m.diffuseRoughness.value=p.diffuseRoughness,p.diffuseRoughnessMap&&(m.diffuseRoughnessMap.value=p.diffuseRoughnessMap,t(p.diffuseRoughnessMap,m.diffuseRoughnessMapTransform))),p.sheen>0&&(m.sheenColor.value.copy(p.sheenColor).multiplyScalar(p.sheen),m.sheenRoughness.value=p.sheenRoughness,p.sheenColorMap&&(m.sheenColorMap.value=p.sheenColorMap,t(p.sheenColorMap,m.sheenColorMapTransform)),p.sheenRoughnessMap&&(m.sheenRoughnessMap.value=p.sheenRoughnessMap,t(p.sheenRoughnessMap,m.sheenRoughnessMapTransform))),p.clearcoat>0&&(m.clearcoat.value=p.clearcoat,m.clearcoatRoughness.value=p.clearcoatRoughness,p.clearcoatMap&&(m.clearcoatMap.value=p.clearcoatMap,t(p.clearcoatMap,m.clearcoatMapTransform)),p.clearcoatRoughnessMap&&(m.clearcoatRoughnessMap.value=p.clearcoatRoughnessMap,t(p.clearcoatRoughnessMap,m.clearcoatRoughnessMapTransform)),p.clearcoatNormalMap&&(m.clearcoatNormalMap.value=p.clearcoatNormalMap,t(p.clearcoatNormalMap,m.clearcoatNormalMapTransform),m.clearcoatNormalScale.value.copy(p.clearcoatNormalScale),p.side===Zt&&m.clearcoatNormalScale.value.negate())),p.dispersion>0&&(m.dispersion.value=p.dispersion),p.retroreflectivity>0&&(m.retroreflectivity.value=p.retroreflectivity),p.iridescence>0&&(m.iridescence.value=p.iridescence,m.iridescenceIOR.value=p.iridescenceIOR,m.iridescenceThicknessMinimum.value=p.iridescenceThicknessMinimum,m.iridescenceThicknessMaximum.value=p.iridescenceThicknessMaximum,p.iridescenceMap&&(m.iridescenceMap.value=p.iridescenceMap,t(p.iridescenceMap,m.iridescenceMapTransform)),p.iridescenceThicknessMap&&(m.iridescenceThicknessMap.value=p.iridescenceThicknessMap,t(p.iridescenceThicknessMap,m.iridescenceThicknessMapTransform))),p.transmission>0&&(m.transmission.value=p.transmission,m.transmissionSamplerMap.value=y.texture,m.transmissionSamplerSize.value.set(y.width,y.height),p.transmissionMap&&(m.transmissionMap.value=p.transmissionMap,t(p.transmissionMap,m.transmissionMapTransform)),m.thickness.value=p.thickness,p.thicknessMap&&(m.thicknessMap.value=p.thicknessMap,t(p.thicknessMap,m.thicknessMapTransform)),m.attenuationDistance.value=p.attenuationDistance,m.attenuationColor.value.copy(p.attenuationColor)),p.anisotropy>0&&(m.anisotropyVector.value.set(p.anisotropy*Math.cos(p.anisotropyRotation),p.anisotropy*Math.sin(p.anisotropyRotation)),p.anisotropyMap&&(m.anisotropyMap.value=p.anisotropyMap,t(p.anisotropyMap,m.anisotropyMapTransform))),m.specularIntensity.value=p.specularIntensity,m.specularColor.value.copy(p.specularColor),p.specularColorMap&&(m.specularColorMap.value=p.specularColorMap,t(p.specularColorMap,m.specularColorMapTransform)),p.specularIntensityMap&&(m.specularIntensityMap.value=p.specularIntensityMap,t(p.specularIntensityMap,m.specularIntensityMapTransform))}function g(m,p){p.matcap&&(m.matcap.value=p.matcap)}function x(m,p){let y=e.get(p).light;m.referencePosition.value.setFromMatrixPosition(y.matrixWorld),m.nearDistance.value=y.shadow.camera.near,m.farDistance.value=y.shadow.camera.far}return{refreshFogUniforms:n,refreshMaterialUniforms:s}}function mM(i,e,t,n){let s={},r={};function o(y,E){let _=E.program;n.uniformBlockBinding(y,_,s[y.id])}function a(y,E){let _=s[y.id];_===void 0&&(g(y),_=l(y),s[y.id]=_,y.addEventListener("dispose",m));let T=E.program;n.updateUBOMapping(y,T);let w=e.render.frame;r[y.id]!==w&&(c(y),r[y.id]=w)}function l(y){let E=i.createBuffer(),_=y.__size,T=y.usage;return i.bindBuffer(i.UNIFORM_BUFFER,E),i.bufferData(i.UNIFORM_BUFFER,_,T),i.bindBuffer(i.UNIFORM_BUFFER,null),E}function c(y){let E=s[y.id],_=y.uniforms,T=y.__cache;i.bindBuffer(i.UNIFORM_BUFFER,E);for(let w=0,v=_.length;w<v;w++){let S=_[w];if(Array.isArray(S))for(let I=0,R=S.length;I<R;I++)h(S[I],w,I,T);else h(S,w,0,T)}i.bindBuffer(i.UNIFORM_BUFFER,null)}function h(y,E,_,T){if(u(y,E,_,T)===!0){let w=y.__offset,v=y.value;if(Array.isArray(v)){let S=0;for(let I=0;I<v.length;I++){let R=v[I],U=x(R,!0);d(R,y.__data,S),S+=U.storage/Float32Array.BYTES_PER_ELEMENT}}else d(v,y.__data,0);i.bufferSubData(i.UNIFORM_BUFFER,w,y.__data)}}function d(y,E,_){typeof y=="number"||typeof y=="boolean"?E[_]=y:y.isMatrix3?(E[_]=y.elements[0],E[_+1]=y.elements[1],E[_+2]=y.elements[2],E[_+3]=0,E[_+4]=y.elements[3],E[_+5]=y.elements[4],E[_+6]=y.elements[5],E[_+7]=0,E[_+8]=y.elements[6],E[_+9]=y.elements[7],E[_+10]=y.elements[8],E[_+11]=0):ArrayBuffer.isView(y)?E.set(y.subarray(0,E.length-_),_):y.toArray(E,_)}function u(y,E,_,T){let w=y.value,v=E+"_"+_;if(Array.isArray(w)){T[v]===void 0&&(T[v]=[]);let S=T[v],I=!1;for(let R=0;R<w.length;R++)f(w[R],S,R)===!0&&(I=!0);return I}return f(w,T,v)}function f(y,E,_){if(E[_]===void 0)return typeof y=="number"||typeof y=="boolean"?E[_]=y:ArrayBuffer.isView(y)?E[_]=y.slice():E[_]=y.clone(),!0;{let T=E[_];if(typeof y=="number"||typeof y=="boolean"){if(T!==y)return E[_]=y,!0}else{if(ArrayBuffer.isView(y))return!0;if(T.equals(y)===!1)return T.copy(y),!0}}return!1}function g(y){let E=y.uniforms,_=0,T=16;for(let v=0,S=E.length;v<S;v++){let I=Array.isArray(E[v])?E[v]:[E[v]];for(let R=0,U=I.length;R<U;R++){let F=I[R],O=Array.isArray(F.value)?F.value:[F.value],C=Array.isArray(E[v])||Array.isArray(F.value),k=_;for(let H=0,te=O.length;H<te;H++){let q=O[H],J=x(q,C),ie=_%T,Se=ie%J.boundary,Re=ie+Se;_+=Se,Re!==0&&T-Re<J.storage&&(_+=T-Re),H===0&&(k=_),_+=J.storage}let X=F.type==="int"?Int32Array:F.type==="uint"?Uint32Array:Float32Array;F.__data=new X((_-k)/Float32Array.BYTES_PER_ELEMENT),F.__offset=k}}let w=_%T;return w>0&&(_+=T-w),y.__size=_,y.__cache={},this}function x(y,E){let _={boundary:0,storage:0};return typeof y=="number"||typeof y=="boolean"?(_.boundary=4,_.storage=4):y.isVector2?(_.boundary=8,_.storage=8):y.isVector3||y.isColor?(_.boundary=16,_.storage=12):y.isVector4?(_.boundary=16,_.storage=16):y.isMatrix3?(_.boundary=16,_.storage=48):y.isMatrix4?(_.boundary=16,_.storage=64):y.isTexture?Ue("WebGLRenderer: Texture samplers can not be part of an uniforms group."):ArrayBuffer.isView(y)?(_.boundary=16,_.storage=y.byteLength):Ue("WebGLRenderer: Unsupported uniform value type.",y),E===!0&&(_.boundary=16,_.storage=Math.ceil(_.storage/16)*16),_}function m(y){let E=y.target;E.removeEventListener("dispose",m),i.deleteBuffer(s[E.id]),delete s[E.id],delete r[E.id]}function p(){for(let y in s)i.deleteBuffer(s[y]);s={},r={}}return{bind:o,update:a,dispose:p}}var gM=new Uint16Array([12469,15057,12620,14925,13266,14620,13807,14376,14323,13990,14545,13625,14713,13328,14840,12882,14931,12528,14996,12233,15039,11829,15066,11525,15080,11295,15085,10976,15082,10705,15073,10495,13880,14564,13898,14542,13977,14430,14158,14124,14393,13732,14556,13410,14702,12996,14814,12596,14891,12291,14937,11834,14957,11489,14958,11194,14943,10803,14921,10506,14893,10278,14858,9960,14484,14039,14487,14025,14499,13941,14524,13740,14574,13468,14654,13106,14743,12678,14818,12344,14867,11893,14889,11509,14893,11180,14881,10751,14852,10428,14812,10128,14765,9754,14712,9466,14764,13480,14764,13475,14766,13440,14766,13347,14769,13070,14786,12713,14816,12387,14844,11957,14860,11549,14868,11215,14855,10751,14825,10403,14782,10044,14729,9651,14666,9352,14599,9029,14967,12835,14966,12831,14963,12804,14954,12723,14936,12564,14917,12347,14900,11958,14886,11569,14878,11247,14859,10765,14828,10401,14784,10011,14727,9600,14660,9289,14586,8893,14508,8533,15111,12234,15110,12234,15104,12216,15092,12156,15067,12010,15028,11776,14981,11500,14942,11205,14902,10752,14861,10393,14812,9991,14752,9570,14682,9252,14603,8808,14519,8445,14431,8145,15209,11449,15208,11451,15202,11451,15190,11438,15163,11384,15117,11274,15055,10979,14994,10648,14932,10343,14871,9936,14803,9532,14729,9218,14645,8742,14556,8381,14461,8020,14365,7603,15273,10603,15272,10607,15267,10619,15256,10631,15231,10614,15182,10535,15118,10389,15042,10167,14963,9787,14883,9447,14800,9115,14710,8665,14615,8318,14514,7911,14411,7507,14279,7198,15314,9675,15313,9683,15309,9712,15298,9759,15277,9797,15229,9773,15166,9668,15084,9487,14995,9274,14898,8910,14800,8539,14697,8234,14590,7790,14479,7409,14367,7067,14178,6621,15337,8619,15337,8631,15333,8677,15325,8769,15305,8871,15264,8940,15202,8909,15119,8775,15022,8565,14916,8328,14804,8009,14688,7614,14569,7287,14448,6888,14321,6483,14088,6171,15350,7402,15350,7419,15347,7480,15340,7613,15322,7804,15287,7973,15229,8057,15148,8012,15046,7846,14933,7611,14810,7357,14682,7069,14552,6656,14421,6316,14251,5948,14007,5528,15356,5942,15356,5977,15353,6119,15348,6294,15332,6551,15302,6824,15249,7044,15171,7122,15070,7050,14949,6861,14818,6611,14679,6349,14538,6067,14398,5651,14189,5311,13935,4958,15359,4123,15359,4153,15356,4296,15353,4646,15338,5160,15311,5508,15263,5829,15188,6042,15088,6094,14966,6001,14826,5796,14678,5543,14527,5287,14377,4985,14133,4586,13869,4257,15360,1563,15360,1642,15358,2076,15354,2636,15341,3350,15317,4019,15273,4429,15203,4732,15105,4911,14981,4932,14836,4818,14679,4621,14517,4386,14359,4156,14083,3795,13808,3437,15360,122,15360,137,15358,285,15355,636,15344,1274,15322,2177,15281,2765,15215,3223,15120,3451,14995,3569,14846,3567,14681,3466,14511,3305,14344,3121,14037,2800,13753,2467,15360,0,15360,1,15359,21,15355,89,15346,253,15325,479,15287,796,15225,1148,15133,1492,15008,1749,14856,1882,14685,1886,14506,1783,14324,1608,13996,1398,13702,1183]),Zi=null;function vM(){return Zi===null&&(Zi=new Bs(gM,16,16,Hn,Ut),Zi.name="DFG_LUT",Zi.minFilter=_t,Zi.magFilter=_t,Zi.wrapS=vi,Zi.wrapT=vi,Zi.generateMipmaps=!1,Zi.needsUpdate=!0),Zi}var nl=class{constructor(e={}){let{canvas:t=id(),context:n=null,depth:s=!0,stencil:r=!1,alpha:o=!1,antialias:a=!1,premultipliedAlpha:l=!0,preserveDrawingBuffer:c=!1,powerPreference:h="default",failIfMajorPerformanceCaveat:d=!1,reversedDepthBuffer:u=!1,outputBufferType:f=ii}=e;this.isWebGLRenderer=!0;let g;if(n!==null){if(typeof WebGLRenderingContext<"u"&&n instanceof WebGLRenderingContext)throw new Error("THREE.WebGLRenderer: WebGL 1 is not supported since r163.");g=n.getContextAttributes().alpha}else g=o;let x=f,m=new Set([Ma,_a,ya]),p=new Set([ii,Gi,$s,us,va,xa]),y=new Uint32Array(4),E=new Int32Array(4),_={textures:[],min:[],max:[],resolution:[]},T=null,w=null,v=[],S=[],I=null;this.domElement=t,this.debug={checkShaderErrors:!0,diagnostics:{keywords:!1},onShaderError:null},this.autoClear=!0,this.autoClearColor=!0,this.autoClearDepth=!0,this.autoClearStencil=!0,this.sortObjects=!0,this.clippingPlanes=[],this.localClippingEnabled=!1,this.toneMapping=Ni,this.toneMappingExposure=1,this.transmissionResolutionScale=1;let R=this,U=!1,F=null,O=null,C=null,k=null;this._outputColorSpace=ci;let X=0,H=0,te=null,q=-1,J=null,ie=new vt,Se=new vt,Re=null,Z=new L(0),ae=0,xe=t.width,ye=t.height,se=1,we=null,ke=null,De=new vt(0,0,xe,ye),tt=new vt(0,0,xe,ye),ct=!1,qe=new Ln,At=new Yo,St=!1,jt=!1,xt=new rt,Di=new P,bt=new vt,oi={background:null,fog:null,environment:null,overrideMaterial:null,isScene:!0},Dt=!1;function ai(){return te===null?se:1}let z=n;function gi(b,N){return t.getContext(b,N)}let it,ot,pe,yt,Ie,Ne,A,M,B,ne,ee,ce,ue,j,$,de,D,Q,K,fe,le,he,Pe;try{let b={alpha:!0,depth:s,stencil:r,antialias:a,premultipliedAlpha:l,preserveDrawingBuffer:c,powerPreference:h,failIfMajorPerformanceCaveat:d};if("setAttribute"in t&&t.setAttribute("data-engine",`three.js r${"187"}`),t.addEventListener("webglcontextlost",Le,!1),t.addEventListener("webglcontextrestored",Ve,!1),t.addEventListener("webglcontextcreationerror",_e,!1),z===null){let N="webgl2";if(z=gi(N,b),z===null)throw gi(N)?new Error("THREE.WebGLRenderer: Error creating WebGL context with your selected attributes."):new Error("THREE.WebGLRenderer: Error creating WebGL context.")}Ge()}catch(b){throw t.removeEventListener("webglcontextlost",Le,!1),t.removeEventListener("webglcontextrestored",Ve,!1),t.removeEventListener("webglcontextcreationerror",_e,!1),Fe("WebGLRenderer: "+b.message),b}function Ge(){it=new Cy(z),it.init(),le=new hM(z,it),ot=new vy(z,it,e,le),pe=new lM(z,it),ot.reversedDepthBuffer&&u&&pe.buffers.depth.setReversed(!0),O=z.createFramebuffer(),C=z.createFramebuffer(),k=z.createFramebuffer(),yt=new Iy(z),Ie=new Z_,Ne=new cM(z,it,pe,Ie,ot,le,yt),A=new Ay(R),M=new L0(z),he=new my(z,M),B=new Ry(z,M,yt,he),ne=new Ly(z,B,M,he,yt),Q=new Dy(z,ot,Ne),$=new xy(Ie),ee=new Y_(R,A,it,ot,he,$),ce=new pM(R,Ie),ue=new j_,j=new iM(it),D=new py(R,A,pe,ne,g,l),de=new aM(R,ne,ot),Pe=new mM(z,yt,ot,pe),K=new gy(z,it,yt),fe=new Py(z,it,yt),yt.programs=ee.programs,R.capabilities=ot,R.extensions=it,R.properties=Ie,R.renderLists=ue,R.shadowMap=de,R.state=pe,R.info=yt}x!==ii&&(I=new Ny(x,t.width,t.height,a,s,r));let re=new kc(R,z);this.xr=re,this.getContext=function(){return z},this.getContextAttributes=function(){return z.getContextAttributes()},this.forceContextLoss=function(){let b=it.get("WEBGL_lose_context");b&&b.loseContext()},this.forceContextRestore=function(){let b=it.get("WEBGL_lose_context");b&&b.restoreContext()},this.getPixelRatio=function(){return se},this.setPixelRatio=function(b){b!==void 0&&(se=b,this.setSize(xe,ye,!1))},this.getSize=function(b){return b.set(xe,ye)},this.setSize=function(b,N,Y=!0){if(re.isPresenting){Ue("WebGLRenderer: Can't change size while VR device is presenting.");return}xe=b,ye=N,t.width=Math.floor(b*se),t.height=Math.floor(N*se),Y===!0&&(t.style.width=b+"px",t.style.height=N+"px"),I!==null&&I.setSize(t.width,t.height),this.setViewport(0,0,b,N)},this.getDrawingBufferSize=function(b){return b.set(xe*se,ye*se).floor()},this.setDrawingBufferSize=function(b,N,Y){xe=b,ye=N,se=Y,t.width=Math.floor(b*Y),t.height=Math.floor(N*Y),this.setViewport(0,0,b,N)},this.setEffects=function(b){if(x===ii){Fe("WebGLRenderer: setEffects() requires outputBufferType set to HalfFloatType or FloatType.");return}if(b){for(let N=0;N<b.length;N++)if(b[N].isOutputPass===!0){Ue("WebGLRenderer: OutputPass is not needed in setEffects(). Tone mapping and color space conversion are applied automatically.");break}}I.setEffects(b||[])},this.getCurrentViewport=function(b){return b.copy(ie)},this.getViewport=function(b){return b.copy(De)},this.setViewport=function(b,N,Y,V){b.isVector4?De.set(b.x,b.y,b.z,b.w):De.set(b,N,Y,V),pe.viewport(ie.copy(De).multiplyScalar(ai()).round())},this.getScissor=function(b){return b.copy(tt)},this.setScissor=function(b,N,Y,V){b.isVector4?tt.set(b.x,b.y,b.z,b.w):tt.set(b,N,Y,V),pe.scissor(Se.copy(tt).multiplyScalar(ai()).round())},this.getScissorTest=function(){return ct},this.setScissorTest=function(b){pe.setScissorTest(ct=b)},this.setOpaqueSort=function(b){we=b},this.setTransparentSort=function(b){ke=b},this.getClearColor=function(b){return b.copy(D.getClearColor())},this.setClearColor=function(){D.setClearColor(...arguments)},this.getClearAlpha=function(){return D.getClearAlpha()},this.setClearAlpha=function(){D.setClearAlpha(...arguments)},this.clear=function(b=!0,N=!0,Y=!0){let V=0;if(b){let G=!1;if(te!==null){let ge=te.texture.format;G=m.has(ge)}if(G){let ge=te.texture.type,Te=p.has(ge),me=D.getClearColor(),be=D.getClearAlpha(),Ce=me.r,Be=me.g,$e=me.b;Te?(y[0]=Ce,y[1]=Be,y[2]=$e,y[3]=be,z.clearBufferuiv(z.COLOR,0,y)):(E[0]=Ce,E[1]=Be,E[2]=$e,E[3]=be,z.clearBufferiv(z.COLOR,0,E))}else V|=z.COLOR_BUFFER_BIT}N&&(V|=z.DEPTH_BUFFER_BIT,this.state.buffers.depth.setMask(!0)),Y&&(V|=z.STENCIL_BUFFER_BIT,this.state.buffers.stencil.setMask(4294967295)),V!==0&&z.clear(V)},this.clearColor=function(){this.clear(!0,!1,!1)},this.clearDepth=function(){this.clear(!1,!0,!1)},this.clearStencil=function(){this.clear(!1,!1,!0)},this.setNodesHandler=function(b){b.setRenderer(this),F=b},this.dispose=function(){t.removeEventListener("webglcontextlost",Le,!1),t.removeEventListener("webglcontextrestored",Ve,!1),t.removeEventListener("webglcontextcreationerror",_e,!1),D.dispose(),ue.dispose(),j.dispose(),Ne.dispose(),Ie.dispose(),A.dispose(),ne.dispose(),B.dispose(),he.dispose(),Pe.dispose(),ee.dispose(),re.dispose(),re.removeEventListener("sessionstart",Fh),re.removeEventListener("sessionend",kh),$n.stop()};function Le(b){b.preventDefault(),_c("WebGLRenderer: Context Lost."),U=!0}function Ve(){_c("WebGLRenderer: Context Restored."),U=!1;let b=yt.autoReset,N=de.enabled,Y=de.autoUpdate,V=de.needsUpdate,G=de.type;Ge(),yt.autoReset=b,de.enabled=N,de.autoUpdate=Y,de.needsUpdate=V,de.type=G}function _e(b){Fe("WebGLRenderer: A WebGL context could not be created. Reason: ",b.statusMessage)}function ft(b){let N=b.target;N.removeEventListener("dispose",ft),Ot(N)}function Ot(b){_n(b),Ie.remove(b)}function _n(b){let N=Ie.get(b).programs;N!==void 0&&(N.forEach(function(Y){ee.releaseProgram(Y)}),b.isShaderMaterial&&ee.releaseShaderCache(b))}this.renderBufferDirect=function(b,N,Y,V,G,ge){N===null&&(N=oi);let Te=G.isMesh&&G.matrixWorld.determinantAffine()<0,me=Rg(b,N,Y,V,G);pe.setMaterial(V,Te);let be=Y.index,Ce=1;if(V.wireframe===!0){if(be=B.getWireframeAttribute(Y),be===void 0)return;Ce=2}let Be=Y.drawRange,$e=Y.attributes.position,Ee=Be.start*Ce,Je=(Be.start+Be.count)*Ce;ge!==null&&(Ee=Math.max(Ee,ge.start*Ce),Je=Math.min(Je,(ge.start+ge.count)*Ce)),be!==null?(Ee=Math.max(Ee,0),Je=Math.min(Je,be.count)):$e!=null&&(Ee=Math.max(Ee,0),Je=Math.min(Je,$e.count));let Ct=Je-Ee;if(Ct<0||Ct===1/0)return;he.setup(G,V,me,Y,be);let gt,mt=K;if(be!==null&&(gt=M.get(be),mt=fe,mt.setIndex(gt)),G.isMesh)V.wireframe===!0?(pe.setLineWidth(V.wireframeLinewidth*ai()),mt.setMode(z.LINES)):mt.setMode(z.TRIANGLES);else if(G.isLine){let $t=V.linewidth;$t===void 0&&($t=1),pe.setLineWidth($t*ai()),G.isLineSegments?mt.setMode(z.LINES):G.isLineLoop?mt.setMode(z.LINE_LOOP):mt.setMode(z.LINE_STRIP)}else G.isPoints?mt.setMode(z.POINTS):G.isSprite&&mt.setMode(z.TRIANGLES);if(G.isBatchedMesh)if(it.get("WEBGL_multi_draw"))mt.renderMultiDraw(G._multiDrawStarts,G._multiDrawCounts,G._multiDrawCount);else{let $t=G._multiDrawStarts,Ae=G._multiDrawCounts,li=G._multiDrawCount,at=be?M.get(be).bytesPerElement:1,Jn=Ie.get(V).currentProgram.getUniforms();for(let Jt=0;Jt<li;Jt++)Jn.setValue(z,"_gl_DrawID",Jt),mt.render($t[Jt]/at,Ae[Jt])}else if(G.isInstancedMesh)mt.renderInstances(Ee,Ct,G.count);else if(Y.isInstancedBufferGeometry){let $t=Y._maxInstanceCount!==void 0?Y._maxInstanceCount:1/0,Ae=Math.min(Y.instanceCount,$t);mt.renderInstances(Ee,Ct,Ae)}else mt.render(Ee,Ct)};function Nh(b,N,Y,V){F!==null&&b.isNodeMaterial&&F.setObject(V,b),St===!0&&$.setState(b,Y,!1),b.transparent===!0&&b.side===Wt&&b.forceSinglePass===!1?(b.side=Zt,b.needsUpdate=!0,lr(b,N,V),b.side=Yi,b.needsUpdate=!0,lr(b,N,V),b.side=Wt):lr(b,N,V)}this.compile=function(b,N,Y=null){Y===null&&(Y=b),F!==null&&F.renderStart(b,N,Y),w=j.get(Y),w.init(N),S.push(w),Y.traverseVisible(function(G){G.isLight&&G.layers.test(N.layers)&&(w.pushLight(G),G.castShadow&&w.pushShadow(G))}),b!==Y&&b.traverseVisible(function(G){G.isLight&&G.layers.test(N.layers)&&(w.pushLight(G),G.castShadow&&w.pushShadow(G))}),w.setupLights(),F!==null&&F.updateLights(w.state.lightsArray),jt=this.localClippingEnabled,St=$.init(this.clippingPlanes,jt),St===!0&&$.setGlobalState(this.clippingPlanes,N),F!==null&&de.render(w.state.shadowsArray,Y,N);let V=new Set;return b.traverse(function(G){if(!(G.isMesh||G.isPoints||G.isLine||G.isSprite))return;let ge=G.material;if(ge)if(Array.isArray(ge))for(let Te=0;Te<ge.length;Te++){let me=ge[Te];Nh(me,Y,N,G),V.add(me)}else Nh(ge,Y,N,G),V.add(ge)}),w=S.pop(),F!==null&&F.renderEnd(),V},this.compileAsync=function(b,N,Y=null){let V=this.compile(b,N,Y);return new Promise(G=>{function ge(){if(V.forEach(function(Te){let be=Ie.get(Te).currentProgram;(be===void 0||be.isReady())&&V.delete(Te)}),V.size===0){G(b);return}setTimeout(ge,10)}it.get("KHR_parallel_shader_compile")!==null?ge():setTimeout(ge,10)})};let Sl=null;function Ag(b){Sl&&Sl(b)}function Fh(){$n.stop()}function kh(){$n.start()}let $n=new Dd;$n.setAnimationLoop(Ag),typeof self<"u"&&$n.setContext(self),this.setAnimationLoop=function(b){Sl=b,re.setAnimationLoop(b),b===null?$n.stop():$n.start()},re.addEventListener("sessionstart",Fh),re.addEventListener("sessionend",kh),this.render=function(b,N){if(N!==void 0&&N.isCamera!==!0){Fe("WebGLRenderer.render: camera is not an instance of THREE.Camera.");return}if(U===!0)return;F!==null&&F.renderStart(b,N);let Y=re.enabled===!0&&re.isPresenting===!0,V=I!==null&&(te===null||Y)&&I.begin(R,te);if(b.matrixWorldAutoUpdate===!0&&b.updateMatrixWorld(),N.parent===null&&N.matrixWorldAutoUpdate===!0&&N.updateMatrixWorld(),re.enabled===!0&&re.isPresenting===!0&&(I===null||I.isCompositing()===!1)&&(re.cameraAutoUpdate===!0&&re.updateCamera(N),N=re.getCamera()),b.isScene===!0&&b.onBeforeRender(R,b,N,te),w=j.get(b,S.length),w.init(N),w.state.textureUnits=Ne.getTextureUnits(),S.push(w),xt.multiplyMatrices(N.projectionMatrix,N.matrixWorldInverse),N.isArrayCamera?At.setFromArrayCamera(N):qe.setFromProjectionMatrix(xt,Ui,N.reversedDepth),jt=this.localClippingEnabled,St=$.init(this.clippingPlanes,jt),T=ue.get(b,v.length),T.init(),v.push(T),this.info.render.frame++,re.enabled===!0&&re.isPresenting===!0){let Te=R.xr.getDepthSensingMesh();Te!==null&&bl(Te,N,-1/0,R.sortObjects)}bl(b,N,0,R.sortObjects),T.finish(),F!==null&&F.updateLights(w.state.lightsArray),R.sortObjects===!0&&T.sort(we,ke),Dt=re.enabled===!1||re.isPresenting===!1||re.hasDepthSensing()===!1,Dt&&D.addToRenderList(T,b),this.info.autoReset===!0&&this.info.reset(),St===!0&&$.beginShadows();let G=w.state.shadowsArray;if(de.render(G,b,N),St===!0&&$.endShadows(),(V&&I.hasRenderPass())===!1){let Te=T.opaque,me=T.transmissive;if(w.setupLights(),N.isArrayCamera){let be=N.cameras;if(me.length>0)for(let Ce=0,Be=be.length;Ce<Be;Ce++){let $e=be[Ce];Oh(Te,me,b,$e)}Dt&&D.render(b);for(let Ce=0,Be=be.length;Ce<Be;Ce++){let $e=be[Ce];zh(T,b,$e,$e.viewport)}}else me.length>0&&Oh(Te,me,b,N),Dt&&D.render(b),zh(T,b,N)}te!==null&&H===0&&(Ne.updateMultisampleRenderTarget(te),Ne.updateRenderTargetMipmap(te)),V&&I.end(R),b.isScene===!0&&b.onAfterRender(R,b,N),he.resetDefaultState(),q=-1,J=null,S.pop(),S.length>0?(w=S[S.length-1],Ne.setTextureUnits(w.state.textureUnits),St===!0&&$.setGlobalState(R.clippingPlanes,w.state.camera)):w=null,v.pop(),v.length>0?T=v[v.length-1]:T=null,F!==null&&F.renderEnd()};function bl(b,N,Y,V){if(b.visible===!1)return;if(b.layers.test(N.layers)){if(b.isGroup)Y=b.renderOrder;else if(b.isLOD)b.autoUpdate===!0&&b.update(N);else if(b.isLight)w.pushLight(b),b.castShadow&&w.pushShadow(b);else if(b.isSprite){let Te=N.isArrayCamera?At:qe;if(!b.frustumCulled||b.intersectsFrustum(Te)){V&&bt.setFromMatrixPosition(b.matrixWorld).applyMatrix4(xt);let me=ne.update(b),be=b.material;be.visible&&T.push(b,me,be,Y,bt.z,null,N)}}else if(b.isMesh||b.isLine||b.isPoints){let Te=N.isArrayCamera?At:qe;if(!b.frustumCulled||b.intersectsFrustum(Te)){let me=ne.update(b),be=b.material;if(V&&(b.boundingSphere!==void 0?(b.boundingSphere===null&&b.computeBoundingSphere(),bt.copy(b.boundingSphere.center)):(me.boundingSphere===null&&me.computeBoundingSphere(),bt.copy(me.boundingSphere.center)),bt.applyMatrix4(b.matrixWorld).applyMatrix4(xt)),Array.isArray(be)){let Ce=me.groups;for(let Be=0,$e=Ce.length;Be<$e;Be++){let Ee=Ce[Be],Je=be[Ee.materialIndex];Je&&Je.visible&&T.push(b,me,Je,Y,bt.z,Ee,N)}}else be.visible&&T.push(b,me,be,Y,bt.z,null,N)}}}let ge=b.children;for(let Te=0,me=ge.length;Te<me;Te++)bl(ge[Te],N,Y,V)}function zh(b,N,Y,V){let{opaque:G,transmissive:ge,transparent:Te}=b;w.setupLightsView(Y),St===!0&&$.setGlobalState(R.clippingPlanes,Y),V&&pe.viewport(ie.copy(V)),G.length>0&&oo(G,N,Y),ge.length>0&&oo(ge,N,Y),Te.length>0&&oo(Te,N,Y),pe.buffers.depth.setTest(!0),pe.buffers.depth.setMask(!0),pe.buffers.color.setMask(!0),pe.setPolygonOffset(!1)}function Oh(b,N,Y,V){if((Y.isScene===!0?Y.overrideMaterial:null)!==null)return;if(w.state.transmissionRenderTarget[V.id]===void 0){let Ee=it.has("EXT_color_buffer_half_float")||it.has("EXT_color_buffer_float");w.state.transmissionRenderTarget[V.id]=new wt(1,1,{generateMipmaps:!0,type:Ee?Ut:ii,minFilter:di,samples:Math.max(4,ot.samples),stencilBuffer:r,resolveDepthBuffer:!1,resolveStencilBuffer:!1,storeMultisampledDepthBuffer:!1,storeMultisampledStencilBuffer:!1,colorSpace:Ye.workingColorSpace})}let ge=w.state.transmissionRenderTarget[V.id],Te=V.viewport||ie;ge.setSize(Te.z*R.transmissionResolutionScale,Te.w*R.transmissionResolutionScale);let me=R.getRenderTarget(),be=R.getActiveCubeFace(),Ce=R.getActiveMipmapLevel();R.setRenderTarget(ge),R.getClearColor(Z),ae=R.getClearAlpha(),ae<1&&R.setClearColor(16777215,.5),R.clear(),Dt&&D.render(Y);let Be=R.toneMapping;R.toneMapping=Ni;let $e=V.viewport;if(V.viewport!==void 0&&(V.viewport=void 0),w.setupLightsView(V),St===!0&&$.setGlobalState(R.clippingPlanes,V),oo(b,Y,V),Ne.updateMultisampleRenderTarget(ge),Ne.updateRenderTargetMipmap(ge),it.has("WEBGL_multisampled_render_to_texture")===!1){let Ee=!1;for(let Je=0,Ct=N.length;Je<Ct;Je++){let gt=N[Je],{object:mt,geometry:$t,material:Ae,group:li}=gt;if(Ae.side===Wt&&mt.layers.test(V.layers)){let at=Ae.side;Ae.side=Zt,Ae.needsUpdate=!0,Bh(mt,Y,V,$t,Ae,li),Ae.side=at,Ae.needsUpdate=!0,Ee=!0}}Ee===!0&&(Ne.updateMultisampleRenderTarget(ge),Ne.updateRenderTargetMipmap(ge))}R.setRenderTarget(me,be,Ce),R.setClearColor(Z,ae),$e!==void 0&&(V.viewport=$e),R.toneMapping=Be}function oo(b,N,Y){let V=N.isScene===!0?N.overrideMaterial:null;for(let G=0,ge=b.length;G<ge;G++){let Te=b[G],{object:me,geometry:be,group:Ce}=Te,Be=Te.material;Be.allowOverride===!0&&V!==null&&(Be=V),me.layers.test(Y.layers)&&Bh(me,N,Y,be,Be,Ce)}}function Bh(b,N,Y,V,G,ge){F!==null&&G.isNodeMaterial&&F.setObject(b,G),b.onBeforeRender(R,N,Y,V,G,ge),b.modelViewMatrix.multiplyMatrices(Y.matrixWorldInverse,b.matrixWorld),b.normalMatrix.getNormalMatrix(b.modelViewMatrix),G.onBeforeRender(R,N,Y,V,b,ge),G.transparent===!0&&G.side===Wt&&G.forceSinglePass===!1?(G.side=Zt,G.needsUpdate=!0,R.renderBufferDirect(Y,N,V,G,b,ge),G.side=Yi,G.needsUpdate=!0,R.renderBufferDirect(Y,N,V,G,b,ge),G.side=Wt):R.renderBufferDirect(Y,N,V,G,b,ge),b.onAfterRender(R,N,Y,V,G,ge)}function Hh(b){let N=0;for(let Y of b)Y.texture!==null&&N++;return N}function lr(b,N,Y){N.isScene!==!0&&(N=oi);let V=Ie.get(b),G=w.state.lights,ge=w.state.shadowsArray,Te=G.state.version,me=ee.getParameters(b,G.state,ge,N,Y,w.state.lightProbeGridArray),be=ee.getProgramCacheKey(me),Ce=V.programs;V.environment=b.isMeshStandardMaterial||b.isMeshLambertMaterial||b.isMeshPhongMaterial?N.environment:null,V.fog=N.fog;let Be=b.isMeshStandardMaterial||b.isMeshLambertMaterial&&!b.envMap||b.isMeshPhongMaterial&&!b.envMap;V.envMap=A.get(b.envMap||V.environment,Be),V.envMapRotation=V.environment!==null&&b.envMap===null?N.environmentRotation:b.envMapRotation,Ce===void 0&&(b.addEventListener("dispose",ft),Ce=new Map,V.programs=Ce,V.programVariants=new Map);let $e=Ce.get(be);if($e!==void 0){if(V.currentProgram===$e&&V.lightsStateVersion===Te)return Gh(b,me),$e}else me.uniforms=ee.getUniforms(b),F!==null&&b.isNodeMaterial&&F.build(b,Y,me),b.onBeforeCompile(me,R),$e=ee.acquireProgram(me,be),Ce.set(be,$e),V.uniforms=me.uniforms;let Ee=V.uniforms;return(!b.isShaderMaterial&&!b.isRawShaderMaterial||b.clipping===!0)&&(Ee.clippingPlanes=$.uniform),Gh(b,me),V.needsLights=Ig(b),V.lightsStateVersion=Te,V.needsLights&&(Ee.ambientLightColor.value=G.state.ambient,Ee.lightProbe.value=G.state.probe,Ee.sunLights.value=G.state.sun,Ee.sunLightShadows.value=G.state.sunShadow,Ee.directionalLights.value=G.state.directional,Ee.directionalLightShadows.value=G.state.directionalShadow,Ee.spotLights.value=G.state.spot,Ee.spotLightShadows.value=G.state.spotShadow,Ee.rectAreaLights.value=G.state.rectArea,Ee.ltc_1.value=G.state.rectAreaLTC1,Ee.ltc_2.value=G.state.rectAreaLTC2,Ee.pointLights.value=G.state.point,Ee.pointLightShadows.value=G.state.pointShadow,Ee.hemisphereLights.value=G.state.hemi,Ee.sunShadowMatrix.value=G.state.sunShadowMatrix,Ee.sunShadowCascade.value=G.state.sunShadowCascade,Ee.directionalShadowMatrix.value=G.state.directionalShadowMatrix,Ee.spotLightMatrix.value=G.state.spotLightMatrix,Ee.spotLightMap.value=G.state.spotLightMap,Ee.pointShadowMatrix.value=G.state.pointShadowMatrix),V.numLightProbeGrids=Hh(w.state.lightProbeGridArray),V.currentProgram=$e,V.uniformsList=null,$e}function Cg(b,N,Y,V,G){let ge=Ie.get(b),Te=ge.currentProgram.id+","+V+","+G,me=ge.programVariants.get(Te);return me===void 0?(me=lr(b,N,Y),ge.programVariants.set(Te,me)):(ge.currentProgram=me,ge.uniformsList=null,ge.outputColorSpace=V,ge.toneMapping=G),me}function Vh(b){if(b.uniformsList===null){let N=b.currentProgram.getUniforms();b.uniformsList=Qs.seqWithValue(N.seq,b.uniforms)}return b.uniformsList}function Gh(b,N){let Y=Ie.get(b);Y.outputColorSpace=N.outputColorSpace,Y.batching=N.batching,Y.batchingColor=N.batchingColor,Y.instancing=N.instancing,Y.instancingColor=N.instancingColor,Y.instancingMorph=N.instancingMorph,Y.skinning=N.skinning,Y.morphTargets=N.morphTargets,Y.morphNormals=N.morphNormals,Y.morphColors=N.morphColors,Y.morphTargetsCount=N.morphTargetsCount,Y.numClippingPlanes=N.numClippingPlanes,Y.numIntersection=N.numClipIntersection,Y.vertexAlphas=N.vertexAlphas,Y.vertexTangents=N.vertexTangents,Y.toneMapping=N.toneMapping}function Rg(b,N,Y,V,G){N.isScene!==!0&&(N=oi),Ne.resetTextureUnits();let ge=N.fog,Te=V.isMeshStandardMaterial||V.isMeshLambertMaterial||V.isMeshPhongMaterial?N.environment:null,me=te===null?R.outputColorSpace:te.isXRRenderTarget===!0?te.texture.colorSpace:Ye.workingColorSpace,be=V.isMeshStandardMaterial||V.isMeshLambertMaterial&&!V.envMap||V.isMeshPhongMaterial&&!V.envMap,Ce=A.get(V.envMap||Te,be),Be=V.vertexColors===!0&&!!Y.attributes.color&&Y.attributes.color.itemSize===4,$e=!!Y.attributes.tangent&&(!!V.normalMap||V.anisotropy>0),Ee=!!Y.morphAttributes.position,Je=!!Y.morphAttributes.normal,Ct=!!Y.morphAttributes.color,gt=Ni;V.toneMapped&&(te===null||te.isXRRenderTarget===!0)&&(gt=R.toneMapping);let mt=Y.morphAttributes.position||Y.morphAttributes.normal||Y.morphAttributes.color,$t=mt!==void 0?mt.length:0,Ae=Ie.get(V),li=w.state.lights;if(St===!0&&(jt===!0||b!==J)){let Mt=b===J&&V.id===q;$.setState(V,b,Mt)}let at=!1,Jn=!1;V.version===Ae.__version?Ae.needsLights&&Ae.lightsStateVersion!==li.state.version||G.isBatchedMesh&&Ae.batching===!1||!G.isBatchedMesh&&Ae.batching===!0||G.isBatchedMesh&&Ae.batchingColor===!0&&G._colorsTexture===null||G.isBatchedMesh&&Ae.batchingColor===!1&&G._colorsTexture!==null||G.isInstancedMesh&&Ae.instancing===!1||!G.isInstancedMesh&&Ae.instancing===!0||G.isSkinnedMesh&&Ae.skinning===!1||!G.isSkinnedMesh&&Ae.skinning===!0||G.isInstancedMesh&&Ae.instancingColor===!0&&G.instanceColor===null||G.isInstancedMesh&&Ae.instancingColor===!1&&G.instanceColor!==null||G.isInstancedMesh&&Ae.instancingMorph===!0&&G.morphTexture===null||G.isInstancedMesh&&Ae.instancingMorph===!1&&G.morphTexture!==null||Ae.envMap!==Ce||V.fog===!0&&Ae.fog!==ge||Ae.numClippingPlanes!==void 0&&(Ae.numClippingPlanes!==$.numPlanes||Ae.numIntersection!==$.numIntersection)||Ae.vertexAlphas!==Be||Ae.vertexTangents!==$e||Ae.morphTargets!==Ee||Ae.morphNormals!==Je||Ae.morphColors!==Ct||Ae.morphTargetsCount!==$t||Ae.numLightProbeGrids!==Hh(w.state.lightProbeGridArray)?at=!0:(Ae.outputColorSpace!==me||Ae.toneMapping!==gt)&&(Jn=!0):(at=!0,Ae.__version=V.version);let Jt=Ae.currentProgram;(at===!0||Jn===!0)&&(Jt=Jn===!0?Cg(V,N,G,me,gt):lr(V,N,G),F&&V.isNodeMaterial&&F.onUpdateProgram(V,Jt,Ae));let ao=!1,Mn=!1,Qn=!1,Qe=Jt.getUniforms(),qt=Ae.uniforms;if(pe.useProgram(Jt.program)&&(ao=!0,Mn=!0,Qn=!0),V.id!==q&&(q=V.id,Mn=!0),ao||J!==b){pe.buffers.depth.getReversed()&&b.reversedDepth!==!0&&(b._reversedDepth=!0,b.updateProjectionMatrix()),Qe.setValue(z,"projectionMatrix",b.projectionMatrix),Qe.setValue(z,"viewMatrix",b.matrixWorldInverse);let Bt=Qe.map.cameraPosition;Bt!==void 0&&Bt.setValue(z,Di.setFromMatrixPosition(b.matrixWorld)),ot.logarithmicDepthBuffer&&Qe.setValue(z,"logDepthBufFC",2/(Math.log(b.far+1)/Math.LN2)),(V.isMeshPhongMaterial||V.isMeshToonMaterial||V.isMeshLambertMaterial||V.isMeshBasicMaterial||V.isMeshStandardMaterial||V.isShaderMaterial)&&Qe.setValue(z,"isOrthographic",b.isOrthographicCamera===!0),J!==b&&(J=b,Mn=!0,Qn=!0)}if(Ae.needsLights&&(li.state.sunShadowMap.length>0&&Qe.setValue(z,"sunShadowMap",li.state.sunShadowMap,Ne),li.state.directionalShadowMap.length>0&&Qe.setValue(z,"directionalShadowMap",li.state.directionalShadowMap,Ne),li.state.spotShadowMap.length>0&&Qe.setValue(z,"spotShadowMap",li.state.spotShadowMap,Ne),li.state.pointShadowMap.length>0&&Qe.setValue(z,"pointShadowMap",li.state.pointShadowMap,Ne)),G.isSkinnedMesh){Qe.setOptional(z,G,"bindMatrix"),Qe.setOptional(z,G,"bindMatrixInverse");let Mt=G.skeleton;Mt&&(Mt.boneTexture===null&&Mt.computeBoneTexture(),Qe.setValue(z,"boneTexture",Mt.boneTexture,Ne))}G.isBatchedMesh&&(Qe.setOptional(z,G,"batchingTexture"),Qe.setValue(z,"batchingTexture",G._matricesTexture,Ne),Qe.setOptional(z,G,"batchingIdTexture"),Qe.setValue(z,"batchingIdTexture",G._indirectTexture,Ne),Qe.setOptional(z,G,"batchingColorTexture"),G._colorsTexture!==null&&Qe.setValue(z,"batchingColorTexture",G._colorsTexture,Ne));let ki=Y.morphAttributes;if((ki.position!==void 0||ki.normal!==void 0||ki.color!==void 0)&&Q.update(G,Y,Jt),(Mn||Ae.receiveShadow!==G.receiveShadow)&&(Ae.receiveShadow=G.receiveShadow,Qe.setValue(z,"receiveShadow",G.receiveShadow)),(V.isMeshStandardMaterial||V.isMeshLambertMaterial||V.isMeshPhongMaterial)&&V.envMap===null&&N.environment!==null&&(qt.envMapIntensity.value=N.environmentIntensity),qt.dfgLUT!==void 0&&(qt.dfgLUT.value=vM()),Mn){if(Qe.setValue(z,"toneMappingExposure",R.toneMappingExposure),Ae.needsLights&&Pg(qt,Qn),ge&&V.fog===!0&&ce.refreshFogUniforms(qt,ge),ce.refreshMaterialUniforms(qt,V,se,ye,w.state.transmissionRenderTarget[b.id]),Ae.needsLights&&Ae.numLightProbeGrids>0){let Mt=_,Bt=0;for(let Qi of w.state.lightProbeGridArray)Qi.texture!==null&&(Mt.textures[Bt]=Qi.texture,Mt.min[Bt]=Qi.boundingBox.min,Mt.max[Bt]=Qi.boundingBox.max,Mt.resolution[Bt]=Qi.resolution,Bt++);for(let Qi in Mt)Mt[Qi].length=Bt;qt.probesSH.value=Mt.textures,qt.probesMin.value=Mt.min,qt.probesMax.value=Mt.max,qt.probesResolution.value=Mt.resolution}Qs.upload(z,Vh(Ae),qt,Ne)}if(V.isShaderMaterial&&V.uniformsNeedUpdate===!0&&(Qs.upload(z,Vh(Ae),qt,Ne),V.uniformsNeedUpdate=!1),V.isSpriteMaterial&&Qe.setValue(z,"center",G.center),Qe.setValue(z,"modelViewMatrix",G.modelViewMatrix),Qe.setValue(z,"normalMatrix",G.normalMatrix),Qe.setValue(z,"modelMatrix",G.matrixWorld),V.uniformsGroups!==void 0){let Mt=V.uniformsGroups;for(let Bt=0,Qi=Mt.length;Bt<Qi;Bt++){let Xh=Mt[Bt];Pe.update(Xh,Jt),Pe.bind(Xh,Jt)}}return Jt}function Pg(b,N){b.ambientLightColor.needsUpdate=N,b.lightProbe.needsUpdate=N,b.sunLights.needsUpdate=N,b.sunLightShadows.needsUpdate=N,b.directionalLights.needsUpdate=N,b.directionalLightShadows.needsUpdate=N,b.pointLights.needsUpdate=N,b.pointLightShadows.needsUpdate=N,b.spotLights.needsUpdate=N,b.spotLightShadows.needsUpdate=N,b.rectAreaLights.needsUpdate=N,b.hemisphereLights.needsUpdate=N}function Ig(b){return b.isMeshLambertMaterial||b.isMeshToonMaterial||b.isMeshPhongMaterial||b.isMeshStandardMaterial||b.isShadowMaterial||b.isShaderMaterial&&b.lights===!0}this.getActiveCubeFace=function(){return X},this.getActiveMipmapLevel=function(){return H},this.getRenderTarget=function(){return te},this.setRenderTargetTextures=function(b,N,Y){let V=Ie.get(b);V.__autoAllocateDepthBuffer=b.resolveDepthBuffer===!1,V.__autoAllocateDepthBuffer===!1&&(V.__useRenderToTexture=!1),Ie.get(b.texture).__webglTexture=N,Ie.get(b.depthTexture).__webglTexture=V.__autoAllocateDepthBuffer?void 0:Y,V.__hasExternalTextures=!0},this.setRenderTargetFramebuffer=function(b,N){let Y=Ie.get(b);Y.__webglFramebuffer=N,Y.__useDefaultFramebuffer=N===void 0},this.setRenderTarget=function(b,N=0,Y=0){te=b,X=N,H=Y;let V=null,G=!1,ge=!1;if(b){let me=Ie.get(b);if(me.__useDefaultFramebuffer!==void 0){pe.bindFramebuffer(z.FRAMEBUFFER,me.__webglFramebuffer),ie.copy(b.viewport),Se.copy(b.scissor),Re=b.scissorTest,pe.viewport(ie),pe.scissor(Se),pe.setScissorTest(Re),q=-1;return}else if(me.__webglFramebuffer===void 0)Ne.setupRenderTarget(b);else if(me.__hasExternalTextures)Ne.rebindTextures(b,Ie.get(b.texture).__webglTexture,Ie.get(b.depthTexture).__webglTexture);else if(b.depthBuffer){let Be=b.depthTexture;if(me.__boundDepthTexture!==Be){if(Be!==null&&Ie.has(Be)&&(b.width!==Be.image.width||b.height!==Be.image.height))throw new Error("THREE.WebGLRenderer: Attached DepthTexture is initialized to the incorrect size.");Ne.setupDepthRenderbuffer(b)}}let be=b.texture;(be.isData3DTexture||be.isDataArrayTexture||be.isCompressedArrayTexture)&&(ge=!0);let Ce=Ie.get(b).__webglFramebuffer;b.isWebGLCubeRenderTarget?(Array.isArray(Ce[N])?V=Ce[N][Y]:V=Ce[N],G=!0):b.samples>0&&Ne.useMultisampledRTT(b)===!1?V=Ie.get(b).__webglMultisampledFramebuffer:Array.isArray(Ce)?V=Ce[Y]:V=Ce,ie.copy(b.viewport),Se.copy(b.scissor),Re=b.scissorTest}else ie.copy(De).multiplyScalar(se).floor(),Se.copy(tt).multiplyScalar(se).floor(),Re=ct;if(Y!==0&&(V=O),pe.bindFramebuffer(z.FRAMEBUFFER,V)&&pe.drawBuffers(b,V),pe.viewport(ie),pe.scissor(Se),pe.setScissorTest(Re),G){let me=Ie.get(b.texture);z.framebufferTexture2D(z.FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_CUBE_MAP_POSITIVE_X+N,me.__webglTexture,Y)}else if(ge){let me=N;for(let be=0;be<b.textures.length;be++){let Ce=Ie.get(b.textures[be]);z.framebufferTextureLayer(z.FRAMEBUFFER,z.COLOR_ATTACHMENT0+be,Ce.__webglTexture,Y,me)}}else if(b!==null&&Y!==0){let me=Ie.get(b.texture);z.framebufferTexture2D(z.FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_2D,me.__webglTexture,Y)}q=-1};function Wh(b){let N=Ie.get(b);return(N.__readFormat!==b.format||N.__readType!==b.type)&&(N.__readFormat=b.format,N.__readType=b.type,N.__formatReadable=ot.textureFormatReadable(b.format),N.__typeReadable=ot.textureTypeReadable(b.type)),N}this.readRenderTargetPixels=function(b,N,Y,V,G,ge,Te,me=0){if(!(b&&b.isWebGLRenderTarget)){Fe("WebGLRenderer.readRenderTargetPixels: renderTarget is not THREE.WebGLRenderTarget.");return}let be=Ie.get(b).__webglFramebuffer;if(b.isWebGLCubeRenderTarget&&Te!==void 0&&(be=be[Te],Array.isArray(be)&&(be=be[0])),be){pe.bindFramebuffer(z.FRAMEBUFFER,be);try{let Ce=b.textures[me],Be=Ce.format,$e=Ce.type;b.textures.length>1&&z.readBuffer(z.COLOR_ATTACHMENT0+me);let Ee=Wh(Ce);if(Ee.__formatReadable===!1){Fe("WebGLRenderer.readRenderTargetPixels: renderTarget is not in RGBA or implementation defined format.");return}if(Ee.__typeReadable===!1){Fe("WebGLRenderer.readRenderTargetPixels: renderTarget is not in UnsignedByteType or implementation defined type.");return}N>=0&&N<=b.width-V&&Y>=0&&Y<=b.height-G&&z.readPixels(N,Y,V,G,le.convert(Be),le.convert($e),ge)}finally{let Ce=te!==null?Ie.get(te).__webglFramebuffer:null;pe.bindFramebuffer(z.FRAMEBUFFER,Ce)}}},this.readRenderTargetPixelsAsync=async function(b,N,Y,V,G,ge,Te,me=0){if(!(b&&b.isWebGLRenderTarget))throw new Error("THREE.WebGLRenderer.readRenderTargetPixels: renderTarget is not THREE.WebGLRenderTarget.");let be=Ie.get(b).__webglFramebuffer;if(b.isWebGLCubeRenderTarget&&Te!==void 0&&(be=be[Te],Array.isArray(be)&&(be=be[0])),be)if(N>=0&&N<=b.width-V&&Y>=0&&Y<=b.height-G){pe.bindFramebuffer(z.FRAMEBUFFER,be);let Ce=b.textures[me],Be=Ce.format,$e=Ce.type;b.textures.length>1&&z.readBuffer(z.COLOR_ATTACHMENT0+me);let Ee=Wh(Ce);if(Ee.__formatReadable===!1)throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: renderTarget is not in RGBA or implementation defined format.");if(Ee.__typeReadable===!1)throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: renderTarget is not in UnsignedByteType or implementation defined type.");let Je=z.createBuffer();z.bindBuffer(z.PIXEL_PACK_BUFFER,Je),z.bufferData(z.PIXEL_PACK_BUFFER,ge.byteLength,z.STREAM_READ),z.readPixels(N,Y,V,G,le.convert(Be),le.convert($e),0),z.bindBuffer(z.PIXEL_PACK_BUFFER,null);let Ct=te!==null?Ie.get(te).__webglFramebuffer:null;pe.bindFramebuffer(z.FRAMEBUFFER,Ct);let gt=z.fenceSync(z.SYNC_GPU_COMMANDS_COMPLETE,0);return z.flush(),await sd(z,gt,4),z.bindBuffer(z.PIXEL_PACK_BUFFER,Je),z.getBufferSubData(z.PIXEL_PACK_BUFFER,0,ge),z.bindBuffer(z.PIXEL_PACK_BUFFER,null),z.deleteBuffer(Je),z.deleteSync(gt),ge}else throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: requested read bounds are out of range.")},this.copyFramebufferToTexture=function(b,N=null,Y=0){let V=Math.pow(2,-Y),G=Math.floor(b.image.width*V),ge=Math.floor(b.image.height*V),Te=N!==null?N.x:0,me=N!==null?N.y:0;Ne.setTexture2D(b,0),z.copyTexSubImage2D(z.TEXTURE_2D,Y,0,0,Te,me,G,ge),pe.unbindTexture()},this.copyTextureToTexture=function(b,N,Y=null,V=null,G=0,ge=0){let Te,me,be,Ce,Be,$e,Ee,Je,Ct,gt=b.isCompressedTexture?b.mipmaps[ge]:b.image;if(Y!==null)Te=Y.max.x-Y.min.x,me=Y.max.y-Y.min.y,be=Y.isBox3?Y.max.z-Y.min.z:1,Ce=Y.min.x,Be=Y.min.y,$e=Y.isBox3?Y.min.z:0;else{let Qe=Math.pow(2,-G);Te=Math.floor(gt.width*Qe),me=Math.floor(gt.height*Qe),b.isDataArrayTexture?be=gt.depth:b.isData3DTexture?be=Math.floor(gt.depth*Qe):be=1,Ce=0,Be=0,$e=0}V!==null?(Ee=V.x,Je=V.y,Ct=V.z):(Ee=0,Je=0,Ct=0);let mt=le.convert(N.format),$t=le.convert(N.type),Ae;N.isData3DTexture?(Ne.setTexture3D(N,0),Ae=z.TEXTURE_3D):N.isDataArrayTexture||N.isCompressedArrayTexture?(Ne.setTexture2DArray(N,0),Ae=z.TEXTURE_2D_ARRAY):(Ne.setTexture2D(N,0),Ae=z.TEXTURE_2D),pe.activeTexture(z.TEXTURE0),pe.pixelStorei(z.UNPACK_FLIP_Y_WEBGL,N.flipY),pe.pixelStorei(z.UNPACK_PREMULTIPLY_ALPHA_WEBGL,N.premultiplyAlpha),pe.pixelStorei(z.UNPACK_ALIGNMENT,N.unpackAlignment);let li=pe.getParameter(z.UNPACK_ROW_LENGTH),at=pe.getParameter(z.UNPACK_IMAGE_HEIGHT),Jn=pe.getParameter(z.UNPACK_SKIP_PIXELS),Jt=pe.getParameter(z.UNPACK_SKIP_ROWS),ao=pe.getParameter(z.UNPACK_SKIP_IMAGES);pe.pixelStorei(z.UNPACK_ROW_LENGTH,gt.width),pe.pixelStorei(z.UNPACK_IMAGE_HEIGHT,gt.height),pe.pixelStorei(z.UNPACK_SKIP_PIXELS,Ce),pe.pixelStorei(z.UNPACK_SKIP_ROWS,Be),pe.pixelStorei(z.UNPACK_SKIP_IMAGES,$e);let Mn=b.isDataArrayTexture||b.isData3DTexture,Qn=N.isDataArrayTexture||N.isData3DTexture;if(b.isDepthTexture){let Qe=Ie.get(b),qt=Ie.get(N),ki=Ie.get(Qe.__renderTarget),Mt=Ie.get(qt.__renderTarget);pe.bindFramebuffer(z.READ_FRAMEBUFFER,ki.__webglFramebuffer),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,Mt.__webglFramebuffer);for(let Bt=0;Bt<be;Bt++)Mn&&(z.framebufferTextureLayer(z.READ_FRAMEBUFFER,z.COLOR_ATTACHMENT0,Ie.get(b).__webglTexture,G,$e+Bt),z.framebufferTextureLayer(z.DRAW_FRAMEBUFFER,z.COLOR_ATTACHMENT0,Ie.get(N).__webglTexture,ge,Ct+Bt)),z.blitFramebuffer(Ce,Be,Ce+Te,Be+me,Ee,Je,Ee+Te,Je+me,z.DEPTH_BUFFER_BIT,z.NEAREST);pe.bindFramebuffer(z.READ_FRAMEBUFFER,null),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,null)}else if(G!==0||b.isRenderTargetTexture||Ie.has(b)){let Qe=Ie.get(b),qt=Ie.get(N);pe.bindFramebuffer(z.READ_FRAMEBUFFER,C),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,k);for(let ki=0;ki<be;ki++)Mn?z.framebufferTextureLayer(z.READ_FRAMEBUFFER,z.COLOR_ATTACHMENT0,Qe.__webglTexture,G,$e+ki):z.framebufferTexture2D(z.READ_FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_2D,Qe.__webglTexture,G),Qn?z.framebufferTextureLayer(z.DRAW_FRAMEBUFFER,z.COLOR_ATTACHMENT0,qt.__webglTexture,ge,Ct+ki):z.framebufferTexture2D(z.DRAW_FRAMEBUFFER,z.COLOR_ATTACHMENT0,z.TEXTURE_2D,qt.__webglTexture,ge),G!==0?z.blitFramebuffer(Ce,Be,Ce+Te,Be+me,Ee,Je,Ee+Te,Je+me,z.COLOR_BUFFER_BIT,z.NEAREST):Qn?z.copyTexSubImage3D(Ae,ge,Ee,Je,Ct+ki,Ce,Be,Te,me):z.copyTexSubImage2D(Ae,ge,Ee,Je,Ce,Be,Te,me);pe.bindFramebuffer(z.READ_FRAMEBUFFER,null),pe.bindFramebuffer(z.DRAW_FRAMEBUFFER,null)}else Qn?b.isDataTexture||b.isData3DTexture?z.texSubImage3D(Ae,ge,Ee,Je,Ct,Te,me,be,mt,$t,gt.data):N.isCompressedArrayTexture?z.compressedTexSubImage3D(Ae,ge,Ee,Je,Ct,Te,me,be,mt,gt.data):z.texSubImage3D(Ae,ge,Ee,Je,Ct,Te,me,be,mt,$t,gt):b.isDataTexture?z.texSubImage2D(z.TEXTURE_2D,ge,Ee,Je,Te,me,mt,$t,gt.data):b.isCompressedTexture?z.compressedTexSubImage2D(z.TEXTURE_2D,ge,Ee,Je,gt.width,gt.height,mt,gt.data):z.texSubImage2D(z.TEXTURE_2D,ge,Ee,Je,Te,me,mt,$t,gt);pe.pixelStorei(z.UNPACK_ROW_LENGTH,li),pe.pixelStorei(z.UNPACK_IMAGE_HEIGHT,at),pe.pixelStorei(z.UNPACK_SKIP_PIXELS,Jn),pe.pixelStorei(z.UNPACK_SKIP_ROWS,Jt),pe.pixelStorei(z.UNPACK_SKIP_IMAGES,ao),ge===0&&N.generateMipmaps===!0&&N.mipmapsAutoUpdate===!0&&z.generateMipmap(Ae),pe.unbindTexture()},this.initRenderTarget=function(b){Ie.get(b).__webglFramebuffer===void 0&&Ne.setupRenderTarget(b)},this.initTexture=function(b){b.isCubeTexture?Ne.setTextureCube(b,0):b.isData3DTexture?Ne.setTexture3D(b,0):b.isDataArrayTexture||b.isCompressedArrayTexture?Ne.setTexture2DArray(b,0):Ne.setTexture2D(b,0),pe.unbindTexture()},this.resetState=function(){X=0,H=0,te=null,pe.reset(),he.reset()},typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}get coordinateSystem(){return Ui}get outputColorSpace(){return this._outputColorSpace}set outputColorSpace(e){this._outputColorSpace=e;let t=this.getContext();t.drawingBufferColorSpace=Ye._getDrawingBufferColorSpace(e),t.unpackColorSpace=Ye._getUnpackColorSpace()}};var xM={count:8e3,fieldRadius:500,minSize:.6,maxSize:3,twinkleSpeed:1.5,rotationSpeed:3e-4,colorPalette:[new L(8956671),new L(16755455),new L(11206655),new L(16768426),new L(16772812),new L(16777215),new L(16746632),new L(8978312),new L(16777096),new L(8978431)]},Gd=class{scene;renderer;starPoints=null;uniforms=null;config;clock=new Vi;disposed=!1;_enabled=!1;constructor(i,e,t){this.scene=i,this.renderer=e,this.config={...xM,...t}}get enabled(){return this._enabled}enable(){this._enabled||this.disposed||(this._enabled=!0,this.createStarField())}disable(){this._enabled&&(this._enabled=!1,this.removeStarField())}toggle(){this._enabled?this.disable():this.enable()}createStarField(){let i=new ut,{count:e,fieldRadius:t,minSize:n,maxSize:s,colorPalette:r}=this.config,o=new Float32Array(e*3),a=new Float32Array(e*3),l=new Float32Array(e),c=new Float32Array(e);for(let d=0;d<e;d++){let u=d*3,f=Math.acos(-1+2*d/e),g=Math.sqrt(e*Math.PI)*f,x=Math.cbrt(Math.random())*t+100;o[u]=x*Math.sin(f)*Math.cos(g),o[u+1]=x*Math.sin(f)*Math.sin(g),o[u+2]=x*Math.cos(f);let m=r[Math.floor(Math.random()*r.length)].clone();m.multiplyScalar(Math.random()*.7+.3),a[u]=m.r,a[u+1]=m.g,a[u+2]=m.b,l[d]=Oe.randFloat(n,s),c[d]=Math.random()*Math.PI*2}i.setAttribute("position",new He(o,3)),i.setAttribute("color",new He(a,3)),i.setAttribute("size",new He(l,1)),i.setAttribute("twinkle",new He(c,1)),this.uniforms=this.createUniforms();let h=this.createMaterial();this.starPoints=new xi(i,h),this.scene.add(this.starPoints)}removeStarField(){this.starPoints&&(this.scene.remove(this.starPoints),this.starPoints.geometry.dispose(),this.starPoints.material.dispose(),this.starPoints=null,this.uniforms=null)}createUniforms(){return{uTime:{value:0},uPixelRatio:{value:this.renderer.getPixelRatio()},uTwinkleSpeed:{value:this.config.twinkleSpeed},uAudioHigh:{value:0}}}createMaterial(){return new ve({uniforms:this.uniforms,vertexShader:`
        attribute float size;
        attribute float twinkle;
        varying vec3 vColor;
        varying float vTwinkle;
        uniform float uTime;
        uniform float uPixelRatio;
        uniform float uTwinkleSpeed;
        uniform float uAudioHigh;
        
        void main() {
          vColor = color;
          vTwinkle = twinkle;
          
          vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
          
          // Twinkle effect
          float twinkleFactor = 0.5 + 0.5 * sin(uTime * uTwinkleSpeed + twinkle * 6.28);
          twinkleFactor = mix(twinkleFactor, 1.0, uAudioHigh);
          
          gl_PointSize = size * uPixelRatio * twinkleFactor * (300.0 / -mvPosition.z);
          gl_Position = projectionMatrix * mvPosition;
        }
      `,fragmentShader:`
        varying vec3 vColor;
        varying float vTwinkle;
        
        void main() {
          // Soft circular point
          vec2 center = gl_PointCoord - 0.5;
          float dist = length(center);
          if (dist > 0.5) discard;
          
          float alpha = 1.0 - smoothstep(0.0, 0.5, dist);
          alpha *= alpha; // More falloff
          
          gl_FragColor = vec4(vColor, alpha);
        }
      `,transparent:!0,depthWrite:!1,blending:Lt,vertexColors:!0})}getTime(){return this.uniforms?.uTime.value??null}update(i){if(!this._enabled||!this.starPoints||!this.uniforms)return;let e=i??this.clock.getDelta(),t=this.clock.getElapsedTime();this.uniforms.uTime.value=t,this.starPoints.rotation.y+=e*this.config.rotationSpeed,this.starPoints.rotation.x+=e*this.config.rotationSpeed*.3}setAudioLevel(i){this.uniforms&&(this.uniforms.uAudioHigh.value=i)}setCount(i){this.config.count=i,this._enabled&&(this.removeStarField(),this.createStarField())}setFieldRadius(i){this.config.fieldRadius=i,this._enabled&&(this.removeStarField(),this.createStarField())}setTwinkleSpeed(i){this.config.twinkleSpeed=i,this.uniforms&&(this.uniforms.uTwinkleSpeed.value=i)}setRotationSpeed(i){this.config.rotationSpeed=i}setMinSize(i){this.config.minSize=i,this._enabled&&(this.removeStarField(),this.createStarField())}setMaxSize(i){this.config.maxSize=i,this._enabled&&(this.removeStarField(),this.createStarField())}getConfig(){return{...this.config}}onResize(){this.uniforms&&(this.uniforms.uPixelRatio.value=this.renderer.getPixelRatio())}dispose(){this.disposed||(this.disposed=!0,this.removeStarField())}};var Wd={type:"change"},Bc={type:"start"},qd={type:"end"},ol=new dn,Xd=new hi,yM=Math.cos(70*Oe.DEG2RAD),kt=new P,yi=2*Math.PI,lt={NONE:-1,ROTATE:0,DOLLY:1,PAN:2,TOUCH_ROTATE:3,TOUCH_PAN:4,TOUCH_DOLLY_PAN:5,TOUCH_DOLLY_ROTATE:6},Oc=1e-6,al=class extends Fr{constructor(e,t=null){super(e,t),this.state=lt.NONE,this.target=new P,this.cursor=new P,this.minDistance=0,this.maxDistance=1/0,this.minZoom=0,this.maxZoom=1/0,this.minTargetRadius=0,this.maxTargetRadius=1/0,this.minPolarAngle=0,this.maxPolarAngle=Math.PI,this.minAzimuthAngle=-1/0,this.maxAzimuthAngle=1/0,this.enableDamping=!1,this.dampingFactor=.05,this.enableZoom=!0,this.zoomSpeed=1,this.enableRotate=!0,this.rotateSpeed=1,this.keyRotateSpeed=1,this.enablePan=!0,this.panSpeed=1,this.screenSpacePanning=!0,this.keyPanSpeed=7,this.zoomToCursor=!1,this.autoRotate=!1,this.autoRotateSpeed=2,this.keys={LEFT:"ArrowLeft",UP:"ArrowUp",RIGHT:"ArrowRight",BOTTOM:"ArrowDown"},this.mouseButtons={LEFT:On.ROTATE,MIDDLE:On.DOLLY,RIGHT:On.PAN},this.touches={ONE:Bn.ROTATE,TWO:Bn.DOLLY_PAN},this.target0=this.target.clone(),this.position0=this.object.position.clone(),this.zoom0=this.object.zoom,this._cursorStyle="auto",this._domElementKeyEvents=null,this._lastPosition=new P,this._lastQuaternion=new ui,this._lastTargetPosition=new P,this._quat=new ui().setFromUnitVectors(e.up,new P(0,1,0)),this._quatInverse=this._quat.clone().invert(),this._spherical=new qs,this._sphericalDelta=new qs,this._scale=1,this._panOffset=new P,this._rotateStart=new oe,this._rotateEnd=new oe,this._rotateDelta=new oe,this._panStart=new oe,this._panEnd=new oe,this._panDelta=new oe,this._dollyStart=new oe,this._dollyEnd=new oe,this._dollyDelta=new oe,this._dollyDirection=new P,this._mouse=new oe,this._performCursorZoom=!1,this._pointers=[],this._pointerPositions={},this._controlActive=!1,this._onPointerMove=MM.bind(this),this._onPointerDown=_M.bind(this),this._onPointerUp=SM.bind(this),this._onContextMenu=RM.bind(this),this._onMouseWheel=TM.bind(this),this._onKeyDown=EM.bind(this),this._onTouchStart=AM.bind(this),this._onTouchMove=CM.bind(this),this._onMouseDown=bM.bind(this),this._onMouseMove=wM.bind(this),this._interceptControlDown=PM.bind(this),this._interceptControlUp=IM.bind(this),this.domElement!==null&&this.connect(this.domElement),this.update()}set cursorStyle(e){this._cursorStyle=e,e==="grab"?this.domElement.style.cursor="grab":this.domElement.style.cursor="auto"}get cursorStyle(){return this._cursorStyle}connect(e){super.connect(e),this.domElement.addEventListener("pointerdown",this._onPointerDown),this.domElement.addEventListener("pointercancel",this._onPointerUp),this.domElement.addEventListener("contextmenu",this._onContextMenu),this.domElement.addEventListener("wheel",this._onMouseWheel,{passive:!1}),this.domElement.ownerDocument.addEventListener("keydown",this._interceptControlDown,{passive:!0,capture:!0}),this.domElement.style.touchAction="none"}disconnect(){this.state=lt.NONE,this.domElement.removeEventListener("pointerdown",this._onPointerDown),this.domElement.ownerDocument.removeEventListener("pointermove",this._onPointerMove),this.domElement.ownerDocument.removeEventListener("pointerup",this._onPointerUp),this.domElement.removeEventListener("pointercancel",this._onPointerUp),this.domElement.removeEventListener("wheel",this._onMouseWheel),this.domElement.removeEventListener("contextmenu",this._onContextMenu),this.stopListenToKeyEvents(),this.domElement.ownerDocument.removeEventListener("keydown",this._interceptControlDown,{capture:!0}),this.domElement.ownerDocument.removeEventListener("keyup",this._interceptControlUp,{capture:!0}),this._controlActive=!1,this._pointers.length=0,this._pointerPositions={},this.domElement.style.touchAction="",this.domElement.style.cursor="auto"}dispose(){this.disconnect()}getPolarAngle(){return this._spherical.phi}getAzimuthalAngle(){return this._spherical.theta}getDistance(){return this.object.position.distanceTo(this.target)}listenToKeyEvents(e){e.addEventListener("keydown",this._onKeyDown),this._domElementKeyEvents=e}stopListenToKeyEvents(){this._domElementKeyEvents!==null&&(this._domElementKeyEvents.removeEventListener("keydown",this._onKeyDown),this._domElementKeyEvents=null)}saveState(){this.target0.copy(this.target),this.position0.copy(this.object.position),this.zoom0=this.object.zoom}reset(){this.target.copy(this.target0),this.object.position.copy(this.position0),this.object.zoom=this.zoom0,this.object.updateProjectionMatrix(),this.dispatchEvent(Wd),this.update(),this.state=lt.NONE}pan(e,t){this._pan(e,t),this.update()}dollyIn(e){this._dollyIn(e),this.update()}dollyOut(e){this._dollyOut(e),this.update()}rotateLeft(e){this._rotateLeft(e),this.update()}rotateUp(e){this._rotateUp(e),this.update()}update(e=null){let t=this.object.position;kt.copy(t).sub(this.target),kt.applyQuaternion(this._quat),this._spherical.setFromVector3(kt),this.autoRotate&&this.state===lt.NONE&&this._rotateLeft(this._getAutoRotationAngle(e)),this.enableDamping?(this._spherical.theta+=this._sphericalDelta.theta*this.dampingFactor,this._spherical.phi+=this._sphericalDelta.phi*this.dampingFactor):(this._spherical.theta+=this._sphericalDelta.theta,this._spherical.phi+=this._sphericalDelta.phi);let n=this.minAzimuthAngle,s=this.maxAzimuthAngle;isFinite(n)&&isFinite(s)&&(n<-Math.PI?n+=yi:n>Math.PI&&(n-=yi),s<-Math.PI?s+=yi:s>Math.PI&&(s-=yi),n<=s?this._spherical.theta=Math.max(n,Math.min(s,this._spherical.theta)):this._spherical.theta=this._spherical.theta>(n+s)/2?Math.max(n,this._spherical.theta):Math.min(s,this._spherical.theta)),this._spherical.phi=Math.max(this.minPolarAngle,Math.min(this.maxPolarAngle,this._spherical.phi)),this._spherical.makeSafe(),this.enableDamping===!0?this.target.addScaledVector(this._panOffset,this.dampingFactor):this.target.add(this._panOffset),this.target.sub(this.cursor),this.target.clampLength(this.minTargetRadius,this.maxTargetRadius),this.target.add(this.cursor);let r=!1;if(this.zoomToCursor&&this._performCursorZoom||this.object.isOrthographicCamera)this._spherical.radius=this._clampDistance(this._spherical.radius);else{let o=this._spherical.radius;this._spherical.radius=this._clampDistance(this._spherical.radius*this._scale),r=o!=this._spherical.radius}if(kt.setFromSpherical(this._spherical),kt.applyQuaternion(this._quatInverse),t.copy(this.target).add(kt),this.object.lookAt(this.target),this.enableDamping===!0?(this._sphericalDelta.theta*=1-this.dampingFactor,this._sphericalDelta.phi*=1-this.dampingFactor,this._panOffset.multiplyScalar(1-this.dampingFactor)):(this._sphericalDelta.set(0,0,0),this._panOffset.set(0,0,0)),this.zoomToCursor&&this._performCursorZoom){let o=null;if(this.object.isPerspectiveCamera){let a=kt.length();o=this._clampDistance(a*this._scale);let l=a-o;this.object.position.addScaledVector(this._dollyDirection,l),this.object.updateMatrixWorld(),r=!!l}else if(this.object.isOrthographicCamera){let a=new P(this._mouse.x,this._mouse.y,0);a.unproject(this.object);let l=this.object.zoom;this.object.zoom=Math.max(this.minZoom,Math.min(this.maxZoom,this.object.zoom/this._scale)),this.object.updateProjectionMatrix(),r=l!==this.object.zoom;let c=new P(this._mouse.x,this._mouse.y,0);c.unproject(this.object),this.object.position.sub(c).add(a),this.object.updateMatrixWorld(),o=kt.length()}else console.warn("WARNING: OrbitControls.js encountered an unknown camera type - zoom to cursor disabled."),this.zoomToCursor=!1;o!==null&&(this.screenSpacePanning?this.target.set(0,0,-1).transformDirection(this.object.matrix).multiplyScalar(o).add(this.object.position):(ol.origin.copy(this.object.position),ol.direction.set(0,0,-1).transformDirection(this.object.matrix),Math.abs(this.object.up.dot(ol.direction))<yM?this.object.lookAt(this.target):(Xd.setFromNormalAndCoplanarPoint(this.object.up,this.target),ol.intersectPlane(Xd,this.target))))}else if(this.object.isOrthographicCamera){let o=this.object.zoom;this.object.zoom=Math.max(this.minZoom,Math.min(this.maxZoom,this.object.zoom/this._scale)),o!==this.object.zoom&&(this.object.updateProjectionMatrix(),r=!0)}return this._scale=1,this._performCursorZoom=!1,r||this._lastPosition.distanceToSquared(this.object.position)>Oc||8*(1-this._lastQuaternion.dot(this.object.quaternion))>Oc||this._lastTargetPosition.distanceToSquared(this.target)>Oc?(this.dispatchEvent(Wd),this._lastPosition.copy(this.object.position),this._lastQuaternion.copy(this.object.quaternion),this._lastTargetPosition.copy(this.target),!0):!1}_getAutoRotationAngle(e){return e!==null?yi/60*this.autoRotateSpeed*e:yi/60/60*this.autoRotateSpeed}_getZoomScale(e){let t=Math.abs(e*.01);return Math.pow(.95,this.zoomSpeed*t)}_rotateLeft(e){this._sphericalDelta.theta-=e}_rotateUp(e){this._sphericalDelta.phi-=e}_panLeft(e,t){kt.setFromMatrixColumn(t,0),kt.multiplyScalar(-e),this._panOffset.add(kt)}_panUp(e,t){this.screenSpacePanning===!0?kt.setFromMatrixColumn(t,1):(kt.setFromMatrixColumn(t,0),kt.crossVectors(this.object.up,kt)),kt.multiplyScalar(e),this._panOffset.add(kt)}_pan(e,t){let n=this.domElement;if(this.object.isPerspectiveCamera){let s=this.object.position;kt.copy(s).sub(this.target);let r=kt.length();r*=Math.tan(this.object.fov/2*Math.PI/180),this._panLeft(2*e*r/n.clientHeight,this.object.matrix),this._panUp(2*t*r/n.clientHeight,this.object.matrix)}else this.object.isOrthographicCamera?(this._panLeft(e*(this.object.right-this.object.left)/this.object.zoom/n.clientWidth,this.object.matrix),this._panUp(t*(this.object.top-this.object.bottom)/this.object.zoom/n.clientHeight,this.object.matrix)):(console.warn("WARNING: OrbitControls.js encountered an unknown camera type - pan disabled."),this.enablePan=!1)}_dollyOut(e){this.object.isPerspectiveCamera||this.object.isOrthographicCamera?this._scale/=e:(console.warn("WARNING: OrbitControls.js encountered an unknown camera type - dolly/zoom disabled."),this.enableZoom=!1)}_dollyIn(e){this.object.isPerspectiveCamera||this.object.isOrthographicCamera?this._scale*=e:(console.warn("WARNING: OrbitControls.js encountered an unknown camera type - dolly/zoom disabled."),this.enableZoom=!1)}_updateZoomParameters(e,t){if(!this.zoomToCursor)return;this._performCursorZoom=!0;let n=this.domElement.getBoundingClientRect(),s=e-n.left,r=t-n.top,o=n.width,a=n.height;this._mouse.x=s/o*2-1,this._mouse.y=-(r/a)*2+1,this._dollyDirection.set(this._mouse.x,this._mouse.y,1).unproject(this.object).sub(this.object.position).normalize()}_clampDistance(e){return Math.max(this.minDistance,Math.min(this.maxDistance,e))}_handleMouseDownRotate(e){this._rotateStart.set(e.clientX,e.clientY)}_handleMouseDownDolly(e){this._updateZoomParameters(e.clientX,e.clientY),this._dollyStart.set(e.clientX,e.clientY)}_handleMouseDownPan(e){this._panStart.set(e.clientX,e.clientY)}_handleMouseMoveRotate(e){this._rotateEnd.set(e.clientX,e.clientY),this._rotateDelta.subVectors(this._rotateEnd,this._rotateStart).multiplyScalar(this.rotateSpeed);let t=this.domElement;this._rotateLeft(yi*this._rotateDelta.x/t.clientHeight),this._rotateUp(yi*this._rotateDelta.y/t.clientHeight),this._rotateStart.copy(this._rotateEnd),this.update()}_handleMouseMoveDolly(e){this._dollyEnd.set(e.clientX,e.clientY),this._dollyDelta.subVectors(this._dollyEnd,this._dollyStart),this._dollyDelta.y>0?this._dollyOut(this._getZoomScale(this._dollyDelta.y)):this._dollyDelta.y<0&&this._dollyIn(this._getZoomScale(this._dollyDelta.y)),this._dollyStart.copy(this._dollyEnd),this.zoomToCursor&&(this._performCursorZoom=!0,this._dollyDirection.set(this._mouse.x,this._mouse.y,1).unproject(this.object).sub(this.object.position).normalize()),this.update()}_handleMouseMovePan(e){this._panEnd.set(e.clientX,e.clientY),this._panDelta.subVectors(this._panEnd,this._panStart).multiplyScalar(this.panSpeed),this._pan(this._panDelta.x,this._panDelta.y),this._panStart.copy(this._panEnd),this.update()}_handleMouseWheel(e){this._updateZoomParameters(e.clientX,e.clientY),e.deltaY<0?this._dollyIn(this._getZoomScale(e.deltaY)):e.deltaY>0&&this._dollyOut(this._getZoomScale(e.deltaY)),this.update()}_handleKeyDown(e){let t=!1;switch(e.code){case this.keys.UP:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateUp(yi*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(0,this.keyPanSpeed),t=!0;break;case this.keys.BOTTOM:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateUp(-yi*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(0,-this.keyPanSpeed),t=!0;break;case this.keys.LEFT:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateLeft(yi*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(this.keyPanSpeed,0),t=!0;break;case this.keys.RIGHT:e.ctrlKey||e.metaKey||e.shiftKey?this.enableRotate&&this._rotateLeft(-yi*this.keyRotateSpeed/this.domElement.clientHeight):this.enablePan&&this._pan(-this.keyPanSpeed,0),t=!0;break}t&&(e.preventDefault(),this.update())}_handleTouchStartRotate(e){if(this._pointers.length===1)this._rotateStart.set(e.pageX,e.pageY);else{let t=this._getSecondPointerPosition(e),n=.5*(e.pageX+t.x),s=.5*(e.pageY+t.y);this._rotateStart.set(n,s)}}_handleTouchStartPan(e){if(this._pointers.length===1)this._panStart.set(e.pageX,e.pageY);else{let t=this._getSecondPointerPosition(e),n=.5*(e.pageX+t.x),s=.5*(e.pageY+t.y);this._panStart.set(n,s)}}_handleTouchStartDolly(e){let t=this._getSecondPointerPosition(e),n=e.pageX-t.x,s=e.pageY-t.y,r=Math.sqrt(n*n+s*s);this._dollyStart.set(0,r)}_handleTouchStartDollyPan(e){this.enableZoom&&this._handleTouchStartDolly(e),this.enablePan&&this._handleTouchStartPan(e)}_handleTouchStartDollyRotate(e){this.enableZoom&&this._handleTouchStartDolly(e),this.enableRotate&&this._handleTouchStartRotate(e)}_handleTouchMoveRotate(e){if(this._pointers.length==1)this._rotateEnd.set(e.pageX,e.pageY);else{let n=this._getSecondPointerPosition(e),s=.5*(e.pageX+n.x),r=.5*(e.pageY+n.y);this._rotateEnd.set(s,r)}this._rotateDelta.subVectors(this._rotateEnd,this._rotateStart).multiplyScalar(this.rotateSpeed);let t=this.domElement;this._rotateLeft(yi*this._rotateDelta.x/t.clientHeight),this._rotateUp(yi*this._rotateDelta.y/t.clientHeight),this._rotateStart.copy(this._rotateEnd)}_handleTouchMovePan(e){if(this._pointers.length===1)this._panEnd.set(e.pageX,e.pageY);else{let t=this._getSecondPointerPosition(e),n=.5*(e.pageX+t.x),s=.5*(e.pageY+t.y);this._panEnd.set(n,s)}this._panDelta.subVectors(this._panEnd,this._panStart).multiplyScalar(this.panSpeed),this._pan(this._panDelta.x,this._panDelta.y),this._panStart.copy(this._panEnd)}_handleTouchMoveDolly(e){let t=this._getSecondPointerPosition(e),n=e.pageX-t.x,s=e.pageY-t.y,r=Math.sqrt(n*n+s*s);this._dollyEnd.set(0,r),this._dollyDelta.set(0,Math.pow(this._dollyEnd.y/this._dollyStart.y,this.zoomSpeed)),this._dollyOut(this._dollyDelta.y),this._dollyStart.copy(this._dollyEnd);let o=(e.pageX+t.x)*.5,a=(e.pageY+t.y)*.5;this._updateZoomParameters(o,a)}_handleTouchMoveDollyPan(e){this.enableZoom&&this._handleTouchMoveDolly(e),this.enablePan&&this._handleTouchMovePan(e)}_handleTouchMoveDollyRotate(e){this.enableZoom&&this._handleTouchMoveDolly(e),this.enableRotate&&this._handleTouchMoveRotate(e)}_addPointer(e){this._pointers.push(e.pointerId)}_removePointer(e){delete this._pointerPositions[e.pointerId];for(let t=0;t<this._pointers.length;t++)if(this._pointers[t]==e.pointerId){this._pointers.splice(t,1);return}}_isTrackingPointer(e){for(let t=0;t<this._pointers.length;t++)if(this._pointers[t]==e.pointerId)return!0;return!1}_trackPointer(e){let t=this._pointerPositions[e.pointerId];t===void 0&&(t=new oe,this._pointerPositions[e.pointerId]=t),t.set(e.pageX,e.pageY)}_getSecondPointerPosition(e){let t=e.pointerId===this._pointers[0]?this._pointers[1]:this._pointers[0];return this._pointerPositions[t]}_customWheelEvent(e){let t=e.deltaMode,n={clientX:e.clientX,clientY:e.clientY,deltaY:e.deltaY};switch(t){case 1:n.deltaY*=16;break;case 2:n.deltaY*=100;break}return e.ctrlKey&&!this._controlActive&&(n.deltaY*=10),n}};function _M(i){this.enabled!==!1&&(this._pointers.length===0&&(this.domElement.setPointerCapture(i.pointerId),this.domElement.ownerDocument.addEventListener("pointermove",this._onPointerMove),this.domElement.ownerDocument.addEventListener("pointerup",this._onPointerUp)),!this._isTrackingPointer(i)&&(this._addPointer(i),i.pointerType==="touch"?this._onTouchStart(i):this._onMouseDown(i),this._cursorStyle==="grab"&&(this.domElement.style.cursor="grabbing")))}function MM(i){this.enabled!==!1&&(i.pointerType==="touch"?this._onTouchMove(i):this._onMouseMove(i))}function SM(i){switch(this._removePointer(i),this._pointers.length){case 0:this.domElement.releasePointerCapture(i.pointerId),this.domElement.ownerDocument.removeEventListener("pointermove",this._onPointerMove),this.domElement.ownerDocument.removeEventListener("pointerup",this._onPointerUp),this.dispatchEvent(qd),this.state=lt.NONE,this._cursorStyle==="grab"&&(this.domElement.style.cursor="grab");break;case 1:let e=this._pointers[0],t=this._pointerPositions[e];this._onTouchStart({pointerId:e,pageX:t.x,pageY:t.y});break}}function bM(i){let e;switch(i.button){case 0:e=this.mouseButtons.LEFT;break;case 1:e=this.mouseButtons.MIDDLE;break;case 2:e=this.mouseButtons.RIGHT;break;default:e=-1}switch(e){case On.DOLLY:if(this.enableZoom===!1)return;this._handleMouseDownDolly(i),this.state=lt.DOLLY;break;case On.ROTATE:if(i.ctrlKey||i.metaKey||i.shiftKey){if(this.enablePan===!1)return;this._handleMouseDownPan(i),this.state=lt.PAN}else{if(this.enableRotate===!1)return;this._handleMouseDownRotate(i),this.state=lt.ROTATE}break;case On.PAN:if(i.ctrlKey||i.metaKey||i.shiftKey){if(this.enableRotate===!1)return;this._handleMouseDownRotate(i),this.state=lt.ROTATE}else{if(this.enablePan===!1)return;this._handleMouseDownPan(i),this.state=lt.PAN}break;default:this.state=lt.NONE}this.state!==lt.NONE&&this.dispatchEvent(Bc)}function wM(i){switch(this.state){case lt.ROTATE:if(this.enableRotate===!1)return;this._handleMouseMoveRotate(i);break;case lt.DOLLY:if(this.enableZoom===!1)return;this._handleMouseMoveDolly(i);break;case lt.PAN:if(this.enablePan===!1)return;this._handleMouseMovePan(i);break}}function TM(i){this.enabled===!1||this.enableZoom===!1||this.state!==lt.NONE||(i.preventDefault(),this.dispatchEvent(Bc),this._handleMouseWheel(this._customWheelEvent(i)),this.dispatchEvent(qd))}function EM(i){this.enabled!==!1&&this._handleKeyDown(i)}function AM(i){switch(this._trackPointer(i),this._pointers.length){case 1:switch(this.touches.ONE){case Bn.ROTATE:if(this.enableRotate===!1){this.state=lt.NONE;break}this._handleTouchStartRotate(i),this.state=lt.TOUCH_ROTATE;break;case Bn.PAN:if(this.enablePan===!1){this.state=lt.NONE;break}this._handleTouchStartPan(i),this.state=lt.TOUCH_PAN;break;default:this.state=lt.NONE}break;case 2:switch(this.touches.TWO){case Bn.DOLLY_PAN:if(this.enableZoom===!1&&this.enablePan===!1)return;this._handleTouchStartDollyPan(i),this.state=lt.TOUCH_DOLLY_PAN;break;case Bn.DOLLY_ROTATE:if(this.enableZoom===!1&&this.enableRotate===!1)return;this._handleTouchStartDollyRotate(i),this.state=lt.TOUCH_DOLLY_ROTATE;break;default:this.state=lt.NONE}break;default:this.state=lt.NONE}this.state!==lt.NONE&&this.dispatchEvent(Bc)}function CM(i){switch(this._trackPointer(i),this.state){case lt.TOUCH_ROTATE:if(this.enableRotate===!1)return;this._handleTouchMoveRotate(i),this.update();break;case lt.TOUCH_PAN:if(this.enablePan===!1)return;this._handleTouchMovePan(i),this.update();break;case lt.TOUCH_DOLLY_PAN:if(this.enableZoom===!1&&this.enablePan===!1)return;this._handleTouchMoveDollyPan(i),this.update();break;case lt.TOUCH_DOLLY_ROTATE:if(this.enableZoom===!1&&this.enableRotate===!1)return;this._handleTouchMoveDollyRotate(i),this.update();break;default:this.state=lt.NONE}}function RM(i){this.enabled!==!1&&i.preventDefault()}function PM(i){i.key==="Control"&&(this._controlActive=!0,this.domElement.ownerDocument.addEventListener("keyup",this._interceptControlUp,{passive:!0,capture:!0}))}function IM(i){i.key==="Control"&&(this._controlActive=!1,this.domElement.ownerDocument.removeEventListener("keyup",this._interceptControlUp,{passive:!0,capture:!0}))}var Zd=class{renderer;camera;scene;lights;controls;starField;canvas;contextLost=!1;onContextLostCb=null;onContextRestoredCb=null;handleContextLost=i=>{i.preventDefault(),this.contextLost=!0,nt.warn("WebGL context lost"),this.onContextLostCb?.()};handleContextRestored=()=>{this.contextLost=!1,nt.info("WebGL context restored"),this.onContextRestoredCb?.()};constructor(i,e){this.canvas=i,this.renderer=NM(i,e),this.camera=FM(i,e),this.scene=new Cn,this.lights=kM(e),Yd(this.scene,e),this.scene.add(this.lights.top),this.scene.add(this.lights.bottom),this.scene.add(this.lights.ambient),this.controls=e?.enableControls===!0?zM(this.camera,this.renderer):null,this.starField=new Gd(this.scene,this.renderer,e?.starField),this.canvas.addEventListener("webglcontextlost",this.handleContextLost),this.canvas.addEventListener("webglcontextrestored",this.handleContextRestored)}isContextLost(){return this.contextLost}onContextChange(i){this.onContextLostCb=i.onLost??null,this.onContextRestoredCb=i.onRestored??null}resize(i,e){let t=Math.max(1,i),n=Math.max(1,e);this.renderer.setSize(t,n),this.camera.aspect=t/n,this.camera.updateProjectionMatrix(),this.starField.onResize()}setBackground(i){Yd(this.scene,{background:i})}setStarFieldEnabled(i){i?this.starField.enable():this.starField.disable()}setStarFieldConfig(i){i.count!==void 0&&this.starField.setCount(i.count),i.fieldRadius!==void 0&&this.starField.setFieldRadius(i.fieldRadius),i.twinkleSpeed!==void 0&&this.starField.setTwinkleSpeed(i.twinkleSpeed),i.rotationSpeed!==void 0&&this.starField.setRotationSpeed(i.rotationSpeed),i.minSize!==void 0&&this.starField.setMinSize(i.minSize),i.maxSize!==void 0&&this.starField.setMaxSize(i.maxSize)}update(i){this.starField.update(i),this.controls?.update()}dispose(){this.canvas.removeEventListener("webglcontextlost",this.handleContextLost),this.canvas.removeEventListener("webglcontextrestored",this.handleContextRestored),this.onContextLostCb=null,this.onContextRestoredCb=null,this.starField.dispose(),this.controls?.dispose(),this.controls=null,DM(this.scene),this.scene.clear(),this.renderer.dispose(),this.renderer.forceContextLoss()}};function DM(i){i.traverse(e=>{let t=e;t.geometry?.dispose();let n=t.material;if(n)for(let s of Array.isArray(n)?n:[n])LM(s)})}function LM(i){for(let e of Object.values(i))e instanceof Gt&&e.dispose();i.dispose()}function Kd(i){return{width:Math.max(1,i.clientWidth),height:Math.max(1,i.clientHeight)}}function UM(i){let e=typeof window>"u"?1:window.devicePixelRatio||1,t=i?.maxPixelRatio??2;return Math.min(e,t)}function NM(i,e){let t=i.getContext("webgl2",{antialias:!0,alpha:!0,stencil:!0,preserveDrawingBuffer:e?.preserveDrawingBuffer??!1}),n=new nl({canvas:i,context:t,antialias:!0,alpha:!0,preserveDrawingBuffer:e?.preserveDrawingBuffer??!1});n.autoClearStencil=!0;let{width:s,height:r}=Kd(i);return n.setSize(s,r),n.setPixelRatio(UM(e)),e?.enableShadows===!0&&(n.shadowMap.enabled=!0,n.shadowMap.type=da),n}function FM(i,e){let t=e?.fov||100,n=e?.near||.1,s=e?.far||1e3,{width:r,height:o}=Kd(i),a=new ti(t,r/o,n,s),l=e?.cameraPosition||{x:0,y:0,z:6};return a.position.set(l.x,l.y,l.z),a.lookAt(0,0,0),a}function kM(i){let e=i?.lightIntensity||{},t=e.top??.7,n=e.bottom??.4,s=e.ambient??1,r=i?.enableShadows===!0,o=new Gs(16777215,t);o.position.set(0,500,2e3),r&&(o.castShadow=!0,o.shadow.mapSize.width=4048,o.shadow.mapSize.height=4048,o.shadow.camera.near=0,o.shadow.camera.far=1e3,o.shadow.camera.left=-200,o.shadow.camera.right=200,o.shadow.camera.top=200,o.shadow.camera.bottom=-200);let a=new Gs(16777215,n);return a.position.set(0,-500,400),r&&(a.castShadow=!0,a.shadow.mapSize.width=5048,a.shadow.mapSize.height=5048,a.shadow.camera.near=.5,a.shadow.camera.far=1e3,a.shadow.camera.left=-200,a.shadow.camera.right=200,a.shadow.camera.top=200,a.shadow.camera.bottom=-200),{top:o,bottom:a,ambient:new Ur(7963286,s)}}function zM(i,e){let t=new al(i,e.domElement);return t.enableDamping=!0,t.dampingFactor=.05,t.enableZoom=!1,t.target.set(0,0,0),t.update(),t}function Yd(i,e){let t=e?.background;if(!t||t.type==="transparent"){i.background=null;return}if(t.type==="solid"&&t.color){i.background=new L(t.color);return}if(t.type==="gradient"&&t.gradient){i.background=OM(t.gradient.colors,t.gradient.direction||"vertical",t.gradient.opacity??t.opacity??1,t.gradient.angle,t.gradient.stops);return}}function OM(i,e,t=1,n,s){let r=document.createElement("canvas");r.width=512,r.height=512;let o=r.getContext("2d");o.globalAlpha=t;let a;return e==="radial"?a=o.createRadialGradient(256,256,0,256,256,512):typeof n=="number"&&Number.isFinite(n)?a=BM(o,n):e==="horizontal"?a=o.createLinearGradient(0,0,512,0):e==="diagonal"?a=o.createLinearGradient(0,0,512,512):a=o.createLinearGradient(0,0,0,512),HM(i.length,s).forEach((l,c)=>{a.addColorStop(Math.max(0,Math.min(1,l)),i[c])}),o.fillStyle=a,o.fillRect(0,0,512,512),new fn(r)}function BM(i,e){let t=i.canvas,n=t.width,s=t.height,r=(e%360-90)*(Math.PI/180),o=Math.cos(r),a=Math.sin(r),l=n/2,c=s/2,h=l-o*l,d=c-a*c,u=l+o*l,f=c+a*c;return i.createLinearGradient(h,d,u,f)}function HM(i,e){if(i<=0)return[0];let t=VM(i,e);return t||(i===1?[0]:i===2?[0,1]:Array.from({length:i},(n,s)=>s/(i-1)))}function VM(i,e){if(!Array.isArray(e)||e.length!==i||i<=0)return;let t=e.map((n,s)=>{let r=Number(n);return Number.isFinite(r)?Math.max(0,Math.min(1,r)):i>1?s/(i-1):0});for(let n=1;n<t.length;n++)t[n]<t[n-1]&&(t[n]=t[n-1]);return t}function $d(i,e=1e-4){e=Math.max(e,Number.EPSILON);let t={},n=i.getIndex(),s=i.getAttribute("position"),r=n?n.count:s.count,o=0,a=Object.keys(i.attributes),l=[],c=new Map,h=[],d=["getX","getY","getZ","getW"],u=e*.5,f=Math.log10(1/e),g=Math.pow(10,f),x=u*g;for(let p=0;p<r;p++){let y=n?n.getX(p):p,E="";for(let _=0,T=a.length;_<T;_++){let w=a[_],v=i.getAttribute(w),S=v.itemSize;for(let I=0;I<S;I++)E+=`${Math.trunc(v[d[I]](y)*g+x)},`}E in t?h.push(t[E]):(l.push(y),t[E]=o,h.push(o),o++)}let m=i.clone();for(let p in i.attributes)m.setAttribute(p,jd(i.attributes[p],l,c));for(let p in i.morphAttributes)m.morphAttributes[p]=i.morphAttributes[p].map(y=>jd(y,l,c));return m.setIndex(h),m}function jd(i,e,t=new Map){let n=i.isInterleavedBufferAttribute,s=n?i.data:i,r=n?s.stride:i.itemSize,o=n?t.get(s):void 0;if(o===void 0){let l=new s.array.constructor(e.length*r);for(let c=0;c<e.length;c++)for(let h=0;h<r;h++)l[c*r+h]=s.array[e[c]*r+h];o=n?new s.constructor(l,r,s.meshPerAttribute):new i.constructor(l,i.itemSize,i.normalized,i.meshPerAttribute),o.setUsage(s.usage),n&&t.set(s,o)}let a=n?new i.constructor(o,i.itemSize,i.offset,i.normalized):o;return a.name=i.name,n||(a.gpuType=i.gpuType),a}function Hc(i=180){let e=new Ei(1,i,i),t=$d(e,1e-4);return e.dispose(),t}function Jd(i,e,t,n,s){let{tX:r,tY:o,tZ:a,freqX:l,freqY:c,freqZ:h,ampX:d,ampY:u,ampZ:f,audioPush:g,audioFreqBoost:x,audioActive:m,responseSpeed:p,listeningBlend:y,thinkingBlend:E,thinkingProgress:_,touches:T,liquidVX:w,liquidVY:v,liquidStretch:S}=i,I=t.length,R=Math.floor(T.length/6),U=m?.3+p*.4:.25,F=E>.01,O=Math.sin(_*Math.PI*2)*1.5,C=Math.cos(_*Math.PI*2.5)*1.5,k=Math.sin(_*Math.PI*3)*1.5,X=Math.sin(_*Math.PI*5)*.3+.7,H=1-Math.pow(_,2),te=Math.sqrt(w*w+v*v),q=te>5e-4,J=q?w/te:0,ie=q?v/te:0,Se=Math.min(te*8,.8),Re=g>.2,Z=Re?Math.min(1,(g-.2)*1.5):0;for(let ae=0;ae<I;ae++){let xe=ae*3,ye=e[xe]??0,se=e[xe+1]??0,we=e[xe+2]??0,ke=t[ae]??1,De=Math.abs(ye)*d+Math.abs(se)*u+Math.abs(we)*f,tt=s(ye*l*.5+r,se*c*.5+o,we*h*.5+a)*.6+s(ye*l*.3+r*.7,se*c*.3+o*.7,we*h*.3+a*.7)*.4,ct=s(ye*l*x+r*1.3,se*c*x+o*1.3,we*h*x+a*1.3),qe=Re?s(ye*l*x*2+r*1.8,se*c*x*2+o*1.8,we*h*x*2+a*1.8)*Z:0,At=.14*De,St=g*.25*De,jt=g*.08*De,xt=At*tt+St*ct+jt*qe,Di=-At*tt*.7+St*.4*ct,bt=xt*(1-y)+Di*y;if(F){let it=s(ye*2+r*3.5+O,se*2+o*3.5+C,we*2+a*3.5+k),ot=s(ye*1+r*2.5-_*3,se*1+o*2.5+_*2.5,we*1+a*2.5-_*3.5),pe=s(ye*.5+r*1.5,se*.5+o*1.5,we*.5+a*1.5),yt=(it*.4+ot*.35+pe*.25)*X*.35*H*De;bt=bt*(1-E)+yt*E}let oi=1+bt;if(R>0){let it=ye*ke,ot=se*ke,pe=we*ke,yt=0;for(let Ie=0;Ie<R;Ie++){let Ne=Ie*6,A=T[Ne+4]??0;if(A<=.01)continue;let M=Math.hypot(it-(T[Ne]??0),ot-(T[Ne+1]??0),pe-(T[Ne+2]??0)),B=2.1;if(M>B)continue;let ne=Math.max(0,1-M/B),ee=Math.pow(ne,3.2),ce=T[Ne+3]??0,ue=T[Ne+5]??0,j=-ce*.42*ee*A,$=Math.sin(M*2.4-ue*5.4)*.24*ee*A;yt+=j+$}yt!==0&&(oi+=Math.max(-.7,Math.min(.5,yt)))}let Dt=ke+(Math.max(.55,Math.min(1.45,oi))-ke)*U;t[ae]=Dt;let ai=ye*Dt,z=se*Dt,gi=we*Dt;if(q){let it=(ye*J+se*ie)*Se*S,ot=it>0?it*.25:it*.15;ai+=J*ot*Dt,z+=ie*ot*Dt}n[xe]=ai,n[xe+1]=z,n[xe+2]=gi}}var Qd=Math.sqrt(3),ef=Math.sqrt(5),kT=.5*(Qd-1),zT=(3-Qd)/6,GM=1/3,$i=1/6,OT=(ef-1)/4,BT=(5-ef)/20,Vc=i=>Math.floor(i)|0;var Gc=new Float64Array([1,1,0,-1,1,0,1,-1,0,-1,-1,0,1,0,1,-1,0,1,1,0,-1,-1,0,-1,0,1,1,0,-1,1,0,1,-1,0,-1,-1]);function tf(i=Math.random){let e=WM(i),t=new Float64Array(e).map(r=>Gc[r%12*3]),n=new Float64Array(e).map(r=>Gc[r%12*3+1]),s=new Float64Array(e).map(r=>Gc[r%12*3+2]);return function(o,a,l){let c,h,d,u,f=(o+a+l)*GM,g=Vc(o+f),x=Vc(a+f),m=Vc(l+f),p=(g+x+m)*$i,y=g-p,E=x-p,_=m-p,T=o-y,w=a-E,v=l-_,S,I,R,U,F,O;T>=w?w>=v?(S=1,I=0,R=0,U=1,F=1,O=0):T>=v?(S=1,I=0,R=0,U=1,F=0,O=1):(S=0,I=0,R=1,U=1,F=0,O=1):w<v?(S=0,I=0,R=1,U=0,F=1,O=1):T<v?(S=0,I=1,R=0,U=0,F=1,O=1):(S=0,I=1,R=0,U=1,F=1,O=0);let C=T-S+$i,k=w-I+$i,X=v-R+$i,H=T-U+2*$i,te=w-F+2*$i,q=v-O+2*$i,J=T-1+3*$i,ie=w-1+3*$i,Se=v-1+3*$i,Re=g&255,Z=x&255,ae=m&255,xe=.6-T*T-w*w-v*v;if(xe<0)c=0;else{let ke=Re+e[Z+e[ae]];xe*=xe,c=xe*xe*(t[ke]*T+n[ke]*w+s[ke]*v)}let ye=.6-C*C-k*k-X*X;if(ye<0)h=0;else{let ke=Re+S+e[Z+I+e[ae+R]];ye*=ye,h=ye*ye*(t[ke]*C+n[ke]*k+s[ke]*X)}let se=.6-H*H-te*te-q*q;if(se<0)d=0;else{let ke=Re+U+e[Z+F+e[ae+O]];se*=se,d=se*se*(t[ke]*H+n[ke]*te+s[ke]*q)}let we=.6-J*J-ie*ie-Se*Se;if(we<0)u=0;else{let ke=Re+1+e[Z+1+e[ae+1]];we*=we,u=we*we*(t[ke]*J+n[ke]*ie+s[ke]*Se)}return 32*(c+h+d+u)}}function WM(i){let t=new Uint8Array(512);for(let n=0;n<512/2;n++)t[n]=n;for(let n=0;n<512/2-1;n++){let s=n+~~(i()*(256-n)),r=t[n];t[n]=t[s],t[s]=r}for(let n=256;n<512;n++)t[n]=t[n-256];return t}var XM=tf(),nf=new WeakMap,sf=new WeakMap;function qM(i,e){let t=sf.get(i);if(!t||t.length!==e.count*3){t=new Float32Array(e.count*3);for(let n=0;n<e.count;n++){let s=e.getX(n),r=e.getY(n),o=e.getZ(n),a=Math.hypot(s,r,o)||1;t[n*3]=s/a,t[n*3+1]=r/a,t[n*3+2]=o/a}sf.set(i,t)}return t}var rf=new WeakMap;function YM(i){let e=rf.get(i);return e||(e={low:0,mid:0,high:0,level:0},rf.set(i,e)),e}function ZM(i){let e=i.length,t=Math.floor(e*.1),n=Math.floor(e*.4),s=Math.floor(e*.7),r=0,o=0,a=0,l=0;for(let c=0;c<e;c++){let h=(i[c]??0)/255;c<t?r+=h:c<n?o+=h:c<s?a+=h:l+=h}return{low:r/t,mid:o/(n-t),high:a/(s-n),ultra:l/(e-s)}}var of={bassSpike:.55,midSpike:.65,highSpike:.35,enabled:!0,reactivity:1.8,sensitivity:.08,breathing:.035,responseSpeed:.65,transientBoost:.4};function Wc(i,e,t,n,s,r,o=1,a=1,l=1,c,h,d,u=1,f=[],g=0,x=0,m=0,p=of,y){let E=performance.now()*3e-5,_=p.enabled;t.getByteFrequencyData(e);let T=_?ZM(e):{low:0,mid:0,high:0,ultra:0},w=Math.min(1,Math.max(0,p.responseSpeed??.65)),v=Math.min(1,Math.max(0,p.transientBoost??.35)),S=p.reactivity??1.8,I=p.breathing??.035,R=YM(i),U=.12+w*.35;R.low+=(T.low-R.low)*U,R.mid+=(T.mid-R.mid)*U,R.high+=(T.high-R.high)*U;let F=T.low*.4+T.mid*.35+T.high*.2+T.ultra*.05;R.level+=(F-R.level)*U;let O=.15+v*.5,C={low:R.low*(1-O)+T.low*O,mid:R.mid*(1-O)+T.mid*O,high:R.high*(1-O)+T.high*O},k=R.level*(1-O)+F*O,X=p.sensitivity??.075,H=Math.max(.01,X)*.75,te=_&&k>H,q=_?C.low*p.bassSpike:0,J=_?C.mid*p.midSpike:0,ie=_?C.high*p.highSpike:0,Se=u*(1+(te?0:I*.15*Math.sin(E*60)));i.scale.set(Se,Se,Se);let Re=_&&te?Math.min(3,(q*.7+J*.9+ie*.5)*S):0,Z=p.spikeDensity??1.5,ae=[];if(f.length>0){let xe=Date.now();for(let ye of f){let se=(xe-ye.startTime)/ye.duration,we;if(se<.25){let ke=se/.25;we=ke*ke}else{let ke=(se-.25)/.75;we=1-Math.pow(ke,3)}we<=.01||ae.push(ye.position.x,ye.position.y,ye.position.z,ye.strength,we,se)}}return{frame:{tX:E*c,tY:E*h,tZ:E*d,freqX:Math.max(.025,n),freqY:Math.max(.025,s),freqZ:Math.max(.025,r),ampX:o,ampY:a,ampZ:l,audioPush:Re,audioFreqBoost:1+Re*Z,audioActive:te,responseSpeed:w,listeningBlend:g,thinkingBlend:x,thinkingProgress:m,touches:ae,liquidVX:y?.velocityX??0,liquidVY:y?.velocityY??0,liquidStretch:y?.stretch??0},audioActive:te}}function af(i,e,t,n,s,r,o=1,a=1,l=1,c,h,d,u=1,f=[],g=0,x=0,m=0,p=of,y){let E=i.geometry.attributes.position;if(!E)return!1;let{frame:_,audioActive:T}=Wc(i,e,t,n,s,r,o,a,l,c,h,d,u,f,g,x,m,p,y),w=nf.get(i);(!w||w.length!==E.count)&&(w=new Float32Array(E.count),w.fill(1),nf.set(i,w));let v=qM(i,E);return Jd(_,v,w,E.array,XM),E.needsUpdate=!0,i.geometry.computeVertexNormals(),T}var lf=class cf{mesh;worker;geometry=null;generation=0;inFlight=!1;spare=null;static create(e,t){if(typeof Worker>"u")return null;try{return new cf(e,t())}catch(n){return nt.warn("Blob displacement worker unavailable; displacing on the main thread.",n),null}}constructor(e,t){this.mesh=e,this.worker=t,t.addEventListener("message",this.onMessage),t.addEventListener("error",this.onError),t.addEventListener("messageerror",this.onError)}get active(){return this.worker!==null}submit(e){let t=this.worker;if(!t)return;let n=this.mesh.geometry,s=n.attributes.position;if(!s||n!==this.geometry&&!this.init(n)||this.inFlight)return;let r=s.count*3,o=this.spare;this.spare=null,(!o||o.positions.length!==r)&&(o={positions:new Float32Array(r),normals:new Float32Array(r)});let a={type:"frame",generation:this.generation,frame:e,positions:o.positions,normals:o.normals};this.inFlight=!0;try{t.postMessage(a,[o.positions.buffer,o.normals.buffer])}catch(l){this.fail(l)}}dispose(){this.worker?.terminate(),this.worker=null,this.geometry=null,this.spare=null}init(e){let t=this.worker,n=e.attributes.position;if(!t||!n)return!1;e.attributes.normal||e.computeVertexNormals(),this.geometry=e,this.generation++,this.spare=null;let s=Float32Array.from(n.array),r=e.index?.array,o=r?r instanceof Uint16Array?Uint16Array.from(r):Uint32Array.from(r):null,a={type:"init",generation:this.generation,positions:s,index:o},l=[s.buffer];o&&l.push(o.buffer);try{return t.postMessage(a,l),!0}catch(c){return this.fail(c),!1}}onMessage=e=>{let t=e.data;if(!t||t.type!=="frame")return;this.inFlight=!1;let n=this.geometry;if(!t.stale&&n&&t.generation===this.generation&&n===this.mesh.geometry){let s=n.attributes.position,r=n.attributes.normal;s&&s.array.length===t.positions.length&&(s.array.set(t.positions),s.needsUpdate=!0),r&&r.array.length===t.normals.length&&(r.array.set(t.normals),r.needsUpdate=!0)}this.spare={positions:t.positions,normals:t.normals}};onError=e=>{this.fail(e)};fail(e){this.worker&&(nt.warn("Blob displacement worker failed; displacing on the main thread.",e),this.worker.terminate(),this.worker=null,this.inFlight=!1)}};var uf=`(function() {
	// node_modules/.pnpm/simplex-noise@4.0.3/node_modules/simplex-noise/dist/esm/simplex-noise.js
	const SQRT3 = /*#__PURE__*/ Math.sqrt(3);
	const SQRT5 = /*#__PURE__*/ Math.sqrt(5);
	.5 * (SQRT3 - 1);
	(3 - SQRT3) / 6;
	const F3 = 1 / 3;
	const G3 = 1 / 6;
	(SQRT5 - 1) / 4;
	(5 - SQRT5) / 20;
	const fastFloor = (x) => Math.floor(x) | 0;
	const grad3 = /*#__PURE__*/ new Float64Array([
		1,
		1,
		0,
		-1,
		1,
		0,
		1,
		-1,
		0,
		-1,
		-1,
		0,
		1,
		0,
		1,
		-1,
		0,
		1,
		1,
		0,
		-1,
		-1,
		0,
		-1,
		0,
		1,
		1,
		0,
		-1,
		1,
		0,
		1,
		-1,
		0,
		-1,
		-1
	]);
	/**
	* Creates a 3D noise function
	* @param random the random function that will be used to build the permutation table
	* @returns {NoiseFunction3D}
	*/
	function createNoise3D(random = Math.random) {
		const perm = buildPermutationTable(random);
		const permGrad3x = new Float64Array(perm).map((v) => grad3[v % 12 * 3]);
		const permGrad3y = new Float64Array(perm).map((v) => grad3[v % 12 * 3 + 1]);
		const permGrad3z = new Float64Array(perm).map((v) => grad3[v % 12 * 3 + 2]);
		return function noise3D(x, y, z) {
			let n0, n1, n2, n3;
			const s = (x + y + z) * F3;
			const i = fastFloor(x + s);
			const j = fastFloor(y + s);
			const k = fastFloor(z + s);
			const t = (i + j + k) * G3;
			const X0 = i - t;
			const Y0 = j - t;
			const Z0 = k - t;
			const x0 = x - X0;
			const y0 = y - Y0;
			const z0 = z - Z0;
			let i1, j1, k1;
			let i2, j2, k2;
			if (x0 >= y0) {
				if (y0 >= z0) {
					i1 = 1;
					j1 = 0;
					k1 = 0;
					i2 = 1;
					j2 = 1;
					k2 = 0;
				} else if (x0 >= z0) {
					i1 = 1;
					j1 = 0;
					k1 = 0;
					i2 = 1;
					j2 = 0;
					k2 = 1;
				} else {
					i1 = 0;
					j1 = 0;
					k1 = 1;
					i2 = 1;
					j2 = 0;
					k2 = 1;
				}
			} else if (y0 < z0) {
				i1 = 0;
				j1 = 0;
				k1 = 1;
				i2 = 0;
				j2 = 1;
				k2 = 1;
			} else if (x0 < z0) {
				i1 = 0;
				j1 = 1;
				k1 = 0;
				i2 = 0;
				j2 = 1;
				k2 = 1;
			} else {
				i1 = 0;
				j1 = 1;
				k1 = 0;
				i2 = 1;
				j2 = 1;
				k2 = 0;
			}
			const x1 = x0 - i1 + G3;
			const y1 = y0 - j1 + G3;
			const z1 = z0 - k1 + G3;
			const x2 = x0 - i2 + 2 * G3;
			const y2 = y0 - j2 + 2 * G3;
			const z2 = z0 - k2 + 2 * G3;
			const x3 = x0 - 1 + 3 * G3;
			const y3 = y0 - 1 + 3 * G3;
			const z3 = z0 - 1 + 3 * G3;
			const ii = i & 255;
			const jj = j & 255;
			const kk = k & 255;
			let t0 = .6 - x0 * x0 - y0 * y0 - z0 * z0;
			if (t0 < 0) n0 = 0;
			else {
				const gi0 = ii + perm[jj + perm[kk]];
				t0 *= t0;
				n0 = t0 * t0 * (permGrad3x[gi0] * x0 + permGrad3y[gi0] * y0 + permGrad3z[gi0] * z0);
			}
			let t1 = .6 - x1 * x1 - y1 * y1 - z1 * z1;
			if (t1 < 0) n1 = 0;
			else {
				const gi1 = ii + i1 + perm[jj + j1 + perm[kk + k1]];
				t1 *= t1;
				n1 = t1 * t1 * (permGrad3x[gi1] * x1 + permGrad3y[gi1] * y1 + permGrad3z[gi1] * z1);
			}
			let t2 = .6 - x2 * x2 - y2 * y2 - z2 * z2;
			if (t2 < 0) n2 = 0;
			else {
				const gi2 = ii + i2 + perm[jj + j2 + perm[kk + k2]];
				t2 *= t2;
				n2 = t2 * t2 * (permGrad3x[gi2] * x2 + permGrad3y[gi2] * y2 + permGrad3z[gi2] * z2);
			}
			let t3 = .6 - x3 * x3 - y3 * y3 - z3 * z3;
			if (t3 < 0) n3 = 0;
			else {
				const gi3 = ii + 1 + perm[jj + 1 + perm[kk + 1]];
				t3 *= t3;
				n3 = t3 * t3 * (permGrad3x[gi3] * x3 + permGrad3y[gi3] * y3 + permGrad3z[gi3] * z3);
			}
			return 32 * (n0 + n1 + n2 + n3);
		};
	}
	/**
	* Builds a random permutation table.
	* This is exported only for (internal) testing purposes.
	* Do not rely on this export.
	* @private
	*/
	function buildPermutationTable(random) {
		const tableSize = 512;
		const p = new Uint8Array(tableSize);
		for (let i = 0; i < tableSize / 2; i++) p[i] = i;
		for (let i = 0; i < tableSize / 2 - 1; i++) {
			const r = i + ~~(random() * (256 - i));
			const aux = p[i];
			p[i] = p[r];
			p[r] = aux;
		}
		for (let i = 256; i < tableSize; i++) p[i] = p[i - 256];
		return p;
	}
	/** Unit directions of an undisplaced sphere's vertices \u2014 the rest pose every frame starts from. */
	function restDirectionsFrom(positions) {
		const count = Math.floor(positions.length / 3);
		const rest = new Float32Array(count * 3);
		for (let i = 0; i < count; i++) {
			const x = positions[i * 3] ?? 0;
			const y = positions[i * 3 + 1] ?? 0;
			const z = positions[i * 3 + 2] ?? 0;
			const length = Math.hypot(x, y, z) || 1;
			rest[i * 3] = x / length;
			rest[i * 3 + 1] = y / length;
			rest[i * 3 + 2] = z / length;
		}
		return rest;
	}
	/**
	* Displace every vertex for one frame.
	*
	* \`previous\` holds each vertex's smoothed radius from the last frame (start it at 1) and is
	* updated in place; \`out\` receives the new positions, xyz-interleaved, and may be the
	* geometry's own position array.
	*/
	function displaceVertices(frame, rest, previous, out, noise3D) {
		const { tX, tY, tZ, freqX, freqY, freqZ, ampX, ampY, ampZ, audioPush, audioFreqBoost, audioActive, responseSpeed, listeningBlend, thinkingBlend, thinkingProgress, touches, liquidVX, liquidVY, liquidStretch } = frame;
		const count = previous.length;
		const touchCount = Math.floor(touches.length / 6);
		const smoothing = audioActive ? .3 + responseSpeed * .4 : .25;
		const thinking = thinkingBlend > .01;
		const thinkPhaseX = Math.sin(thinkingProgress * Math.PI * 2) * 1.5;
		const thinkPhaseY = Math.cos(thinkingProgress * Math.PI * 2.5) * 1.5;
		const thinkPhaseZ = Math.sin(thinkingProgress * Math.PI * 3) * 1.5;
		const thinkPulse = Math.sin(thinkingProgress * Math.PI * 5) * .3 + .7;
		const thinkFade = 1 - Math.pow(thinkingProgress, 2);
		const velocityMagnitude = Math.sqrt(liquidVX * liquidVX + liquidVY * liquidVY);
		const liquid = velocityMagnitude > 5e-4;
		const velDirX = liquid ? liquidVX / velocityMagnitude : 0;
		const velDirY = liquid ? liquidVY / velocityMagnitude : 0;
		const velocityInfluence = Math.min(velocityMagnitude * 8, .8);
		const detailOn = audioPush > .2;
		const detailWeight = detailOn ? Math.min(1, (audioPush - .2) * 1.5) : 0;
		for (let i = 0; i < count; i++) {
			const o = i * 3;
			const dx = rest[o] ?? 0;
			const dy = rest[o + 1] ?? 0;
			const dz = rest[o + 2] ?? 0;
			const prev = previous[i] ?? 1;
			const amplitudeMultiplier = Math.abs(dx) * ampX + Math.abs(dy) * ampY + Math.abs(dz) * ampZ;
			const idleNoise = noise3D(dx * freqX * .5 + tX, dy * freqY * .5 + tY, dz * freqZ * .5 + tZ) * .6 + noise3D(dx * freqX * .3 + tX * .7, dy * freqY * .3 + tY * .7, dz * freqZ * .3 + tZ * .7) * .4;
			const spikeNoise = noise3D(dx * freqX * audioFreqBoost + tX * 1.3, dy * freqY * audioFreqBoost + tY * 1.3, dz * freqZ * audioFreqBoost + tZ * 1.3);
			const detailNoise = detailOn ? noise3D(dx * freqX * audioFreqBoost * 2 + tX * 1.8, dy * freqY * audioFreqBoost * 2 + tY * 1.8, dz * freqZ * audioFreqBoost * 2 + tZ * 1.8) * detailWeight : 0;
			const idleAmp = .14 * amplitudeMultiplier;
			const audioAmp = audioPush * .25 * amplitudeMultiplier;
			const audioDetail = audioPush * .08 * amplitudeMultiplier;
			const speakingDisplacement = idleAmp * idleNoise + audioAmp * spikeNoise + audioDetail * detailNoise;
			const listeningDisplacement = -idleAmp * idleNoise * .7 + audioAmp * .4 * spikeNoise;
			let finalDisplacement = speakingDisplacement * (1 - listeningBlend) + listeningDisplacement * listeningBlend;
			if (thinking) {
				const thinkNoise1 = noise3D(dx * 2 + tX * 3.5 + thinkPhaseX, dy * 2 + tY * 3.5 + thinkPhaseY, dz * 2 + tZ * 3.5 + thinkPhaseZ);
				const thinkNoise2 = noise3D(dx * 1 + tX * 2.5 - thinkingProgress * 3, dy * 1 + tY * 2.5 + thinkingProgress * 2.5, dz * 1 + tZ * 2.5 - thinkingProgress * 3.5);
				const thinkNoise3 = noise3D(dx * .5 + tX * 1.5, dy * .5 + tY * 1.5, dz * .5 + tZ * 1.5);
				const thinkingDisplacement = (thinkNoise1 * .4 + thinkNoise2 * .35 + thinkNoise3 * .25) * thinkPulse * .35 * thinkFade * amplitudeMultiplier;
				finalDisplacement = finalDisplacement * (1 - thinkingBlend) + thinkingDisplacement * thinkingBlend;
			}
			let displacement = 1 + finalDisplacement;
			if (touchCount > 0) {
				const vx = dx * prev;
				const vy = dy * prev;
				const vz = dz * prev;
				let touchDisplacement = 0;
				for (let t = 0; t < touchCount; t++) {
					const b = t * 6;
					const ease = touches[b + 4] ?? 0;
					if (ease <= .01) continue;
					const dist = Math.hypot(vx - (touches[b] ?? 0), vy - (touches[b + 1] ?? 0), vz - (touches[b + 2] ?? 0));
					const influenceRadius = 2.1;
					if (dist > influenceRadius) continue;
					const influence = Math.max(0, 1 - dist / influenceRadius);
					const smoothInfluence = Math.pow(influence, 3.2);
					const strength = touches[b + 3] ?? 0;
					const progress = touches[b + 5] ?? 0;
					const sink = -strength * .42 * smoothInfluence * ease;
					const wave = Math.sin(dist * 2.4 - progress * 5.4) * .24 * smoothInfluence * ease;
					touchDisplacement += sink + wave;
				}
				if (touchDisplacement !== 0) displacement += Math.max(-.7, Math.min(.5, touchDisplacement));
			}
			const smoothed = prev + (Math.max(.55, Math.min(1.45, displacement)) - prev) * smoothing;
			previous[i] = smoothed;
			let px = dx * smoothed;
			let py = dy * smoothed;
			const pz = dz * smoothed;
			if (liquid) {
				const stretchAmount = (dx * velDirX + dy * velDirY) * velocityInfluence * liquidStretch;
				const deformation = stretchAmount > 0 ? stretchAmount * .25 : stretchAmount * .15;
				px += velDirX * deformation * smoothed;
				py += velDirY * deformation * smoothed;
			}
			out[o] = px;
			out[o + 1] = py;
			out[o + 2] = pz;
		}
	}
	/**
	* Smooth vertex normals for a triangle mesh \u2014 the same area-weighted accumulation as three's
	* \`BufferGeometry.computeVertexNormals()\`, so a worker-displaced blob shades exactly like one
	* displaced on the main thread.
	*/
	function computeVertexNormalsInto(positions, index, out) {
		out.fill(0);
		const face = (a, b, c, accumulate) => {
			const ax = positions[a * 3] ?? 0, ay = positions[a * 3 + 1] ?? 0, az = positions[a * 3 + 2] ?? 0;
			const bx = positions[b * 3] ?? 0, by = positions[b * 3 + 1] ?? 0, bz = positions[b * 3 + 2] ?? 0;
			const cx = positions[c * 3] ?? 0, cy = positions[c * 3 + 1] ?? 0, cz = positions[c * 3 + 2] ?? 0;
			const cbx = cx - bx, cby = cy - by, cbz = cz - bz;
			const abx = ax - bx, aby = ay - by, abz = az - bz;
			const nx = cby * abz - cbz * aby;
			const ny = cbz * abx - cbx * abz;
			const nz = cbx * aby - cby * abx;
			write(a, nx, ny, nz, accumulate);
			write(b, nx, ny, nz, accumulate);
			write(c, nx, ny, nz, accumulate);
		};
		const write = (v, nx, ny, nz, accumulate) => {
			const o = v * 3;
			if (accumulate) {
				out[o] = (out[o] ?? 0) + nx;
				out[o + 1] = (out[o + 1] ?? 0) + ny;
				out[o + 2] = (out[o + 2] ?? 0) + nz;
			} else {
				out[o] = nx;
				out[o + 1] = ny;
				out[o + 2] = nz;
			}
		};
		if (index) for (let i = 0; i + 2 < index.length; i += 3) face(index[i] ?? 0, index[i + 1] ?? 0, index[i + 2] ?? 0, true);
		else {
			const count = Math.floor(positions.length / 3);
			for (let i = 0; i + 2 < count; i += 3) face(i, i + 1, i + 2, false);
		}
		const count = Math.floor(out.length / 3);
		for (let i = 0; i < count; i++) {
			const x = out[i * 3] ?? 0, y = out[i * 3 + 1] ?? 0, z = out[i * 3 + 2] ?? 0;
			const length = Math.hypot(x, y, z) || 1;
			out[i * 3] = x / length;
			out[i * 3 + 1] = y / length;
			out[i * 3 + 2] = z / length;
		}
	}
	// src/avatar/renderers/blob-xyz/displacementProtocol.ts
	/**
	* The message protocol between BlobXyz and its displacement worker, as a plain function so
	* it can be unit-tested without a real Worker (the worker entry only wires it to \`self\`).
	*
	*   main \u2192 worker  \`init\`   a fresh geometry: its rest positions and triangle index
	*   main \u2192 worker  \`frame\`  one frame's numbers, plus two buffers to write into (transferred)
	*   worker \u2192 main  \`frame\`  the same two buffers back, filled with positions and normals
	*
	* Every message carries a \`generation\`, bumped on each \`init\`. A mesh-detail change rebuilds
	* the geometry while a frame for the old one may still be in flight; its reply comes back
	* marked stale and its buffers are simply recycled, never written into the new geometry.
	*
	* The per-vertex smoothing state lives HERE, on the worker side \u2014 it is what makes the
	* surface ease from frame to frame instead of jumping, and it is per vertex, so it stays
	* with the code that walks the vertices.
	*/
	/** Returns the worker's message handler; a reply is \`{ message, transfer }\` or null. */
	function createDisplacementHandler(noise3D) {
		let state = null;
		return (msg) => {
			if (msg.type === "init") {
				const rest = restDirectionsFrom(msg.positions);
				const previous = new Float32Array(rest.length / 3);
				previous.fill(1);
				state = {
					generation: msg.generation,
					rest,
					previous,
					index: msg.index
				};
				return null;
			}
			const { positions, normals } = msg;
			const transfer = [positions.buffer, normals.buffer];
			const current = state;
			if (!current || msg.generation !== current.generation || positions.length !== current.rest.length) return {
				message: {
					type: "frame",
					generation: msg.generation,
					stale: true,
					positions,
					normals
				},
				transfer
			};
			displaceVertices(msg.frame, current.rest, current.previous, positions, noise3D);
			computeVertexNormalsInto(positions, current.index, normals);
			return {
				message: {
					type: "frame",
					generation: msg.generation,
					stale: false,
					positions,
					normals
				},
				transfer
			};
		};
	}
	// src/avatar/renderers/blob-xyz/displacement.worker.ts
	/**
	* The blob's displacement worker. Imported by \`displacementWorker.ts\` with Vite's
	* \`?worker&inline\`, so the library build bundles this file \u2014 and simplex-noise with it \u2014
	* into one self-contained script carried inside the package: consumers need no worker
	* support from their own bundler, and nothing here resolves a bare import at runtime.
	*/
	const handle = createDisplacementHandler(createNoise3D());
	const scope = self;
	scope.onmessage = (event) => {
		const reply = handle(event.data);
		if (reply) scope.postMessage(reply.message, reply.transfer);
	};
})();
`,hf=typeof self<"u"&&self.Blob&&new Blob(["(self.URL || self.webkitURL).revokeObjectURL(self.location.href);",uf],{type:"text/javascript;charset=utf-8"});function df(i){let e;try{if(e=hf&&(self.URL||self.webkitURL).createObjectURL(hf),!e)throw"";let t=new Worker(e,{name:i?.name});return t.addEventListener("error",()=>{(self.URL||self.webkitURL).revokeObjectURL(e)}),t}catch{return new Worker("data:text/javascript;charset=utf-8,"+encodeURIComponent(uf),{name:i?.name})}}function ff(){return new df({name:"kwami-blob-displacement"})}var pf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var mf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  // Only calculate specular if shininess > 0
  float spec = 0.0;
  if(shininess > 0.0) {
    // Scale shininess to be more intuitive (0-200 range)
    // Lower values = less shine, higher values = more shine
    float adjustedShininess = max(1.0, shininess);
    float specIntensity = shininess / 200.0; // Normalize intensity
    spec = pow(max(dot(viewDir,reflectDir),0.),adjustedShininess) * specIntensity;
  }
  vec3 specular=specular_color*spec;
  float angle=atan(vPosition.y,vPosition.x);
  vec3 weights=.5+.5*vec3(cos(angle),cos(angle-2.09439510239),cos(angle-4.18879020479));
  float total=weights.x+weights.y+weights.z+0.0001;
  weights/=total;
  vec3 _color=_color1*weights.x+_color2*weights.y+_color3*weights.z;
  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(0.4+rim*0.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha = opacity;

  if (useBackgroundTexture) {
    // When a blob surface texture is provided, use it as the primary color
    // (independent from material alpha used for transparency)
    vec3 backgroundColor = texture2D(backgroundTexture, vUv).rgb;
    finalColor = backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Xc(i){let e=i.opacity<.999;return new ve({vertexShader:pf,fragmentShader:mf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var gf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var vf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  // Only calculate specular if shininess > 0
  float spec = 0.0;
  if(shininess > 0.0) {
    // Scale shininess to be more intuitive (0-200 range)
    // Lower values = less shine, higher values = more shine
    float adjustedShininess = max(1.0, shininess);
    float specIntensity = shininess / 200.0; // Normalize intensity
    spec = pow(max(dot(viewDir,reflectDir),0.),adjustedShininess) * specIntensity;
  }
  vec3 specular=specular_color*spec;
  
  // Normalize Y position to range [0, 1] based on blob radius
  // Assuming the blob is roughly spherical with radius ~1
  float normalizedY = (vPosition.y + 1.0) / 2.0; // Maps from [-1, 1] to [0, 1]
  
  vec3 _color;
  
  // Create three bands: top (color1), middle (color2), bottom (color3)
  // Top band: normalizedY > 0.66
  // Middle band (donut): 0.33 < normalizedY < 0.66
  // Bottom band: normalizedY < 0.33
  
  if (normalizedY > 0.66) {
    // Top zone: transition from color2 to color1
    float t = (normalizedY - 0.66) / 0.34; // Normalize to [0, 1]
    _color = mix(_color2, _color1, smoothstep(0.0, 1.0, t));
  } else if (normalizedY > 0.33) {
    // Middle zone (donut): pure color2 with slight gradients at edges
    float distFromCenter = abs(normalizedY - 0.5) / 0.17; // Distance from center of middle band
    _color = _color2;
  } else {
    // Bottom zone: transition from color2 to color3
    float t = normalizedY / 0.33; // Normalize to [0, 1]
    _color = mix(_color3, _color2, smoothstep(0.0, 1.0, t));
  }
  
  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(0.4+rim*0.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha = opacity;

  if (useBackgroundTexture) {
    vec3 backgroundColor = texture2D(backgroundTexture, vUv).rgb;
    finalColor = backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function xf(i){let e=i.opacity<.999;return new ve({vertexShader:gf,fragmentShader:vf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var yf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=(modelViewMatrix*vec4(position,1.)).xyz;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var _f=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

float vintageStripes(float x,float frequency,float width){
  return smoothstep(.5-width*.5,.5+width*.5,mod(x*frequency+.5,1.));
}

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  // Only calculate specular if shininess > 0
  float spec = 0.0;
  if(shininess > 0.0) {
    // Scale shininess to be more intuitive (0-200 range)
    // Lower values = less shine, higher values = more shine
    float adjustedShininess = max(1.0, shininess);
    float specIntensity = shininess / 200.0; // Normalize intensity
    spec = pow(max(dot(viewDir,reflectDir),0.),adjustedShininess) * specIntensity;
  }
  vec3 specular=specular_color*spec;
  
  // Create vintage stripes using the Tricolor colors
  float stripeX=vintageStripes(vPosition.x,5.,.1);
  float stripeY=vintageStripes(vPosition.y,5.,.1);
  float stripeZ=vintageStripes(vPosition.z,5.,.1);
  
  // Mix colors based on stripes
  vec3 color=mix(_color1,_color2,stripeX);
  color=mix(color,_color3,stripeY*0.5);
  
  vec3 finalColor=clamp(color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(0.4+rim*0.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha = opacity;

  if (useBackgroundTexture) {
    vec3 backgroundColor = texture2D(backgroundTexture, vUv).rgb;
    finalColor = backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Mf(i){let e=i.opacity,t=e<.999;return new ve({vertexShader:yf,fragmentShader:_f,wireframe:i.wireframe,lights:!1,transparent:t,depthWrite:!t,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:e},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Sf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var bf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

vec3 mod289(vec3 x){return x-floor(x*(1./289.))*289.;}
vec4 mod289(vec4 x){return x-floor(x*(1./289.))*289.;}
vec4 permute(vec4 x){return mod289(((x*34.)+1.)*x);}
vec4 taylorInvSqrt(vec4 r){return 1.79284291400159-.85373472095314*r;}

float snoise(vec3 v){
  const vec2 C=vec2(1./6.,1./3.);
  const vec4 D=vec4(0.,.5,1.,2.);
  vec3 i=floor(v+dot(v,C.yyy));
  vec3 x0=v-i+dot(i,C.xxx);
  vec3 g=step(x0.yzx,x0.xyz);
  vec3 l=1.-g;
  vec3 i1=min(g.xyz,l.zxy);
  vec3 i2=max(g.xyz,l.zxy);
  vec3 x1=x0-i1+C.xxx;
  vec3 x2=x0-i2+C.yyy;
  vec3 x3=x0-D.yyy;
  i=mod289(i);
  vec4 p=permute(permute(permute(
    i.z+vec4(0.,i1.z,i2.z,1.))
    +i.y+vec4(0.,i1.y,i2.y,1.))
    +i.x+vec4(0.,i1.x,i2.x,1.));
  float n_=.142857142857;
  vec3 ns=n_*D.wyz-D.xzx;
  vec4 j=p-49.*floor(p*ns.z*ns.z);
  vec4 x_=floor(j*ns.z);
  vec4 y_=floor(j-7.*x_);
  vec4 x=x_*ns.x+ns.yyyy;
  vec4 y=y_*ns.x+ns.yyyy;
  vec4 h=1.-abs(x)-abs(y);
  vec4 b0=vec4(x.xy,y.xy);
  vec4 b1=vec4(x.zw,y.zw);
  vec4 s0=floor(b0)*2.+1.;
  vec4 s1=floor(b1)*2.+1.;
  vec4 sh=-step(h,vec4(0.));
  vec4 a0=b0.xzyw+s0.xzyw*sh.xxyy;
  vec4 a1=b1.xzyw+s1.xzyw*sh.zzww;
  vec3 p0=vec3(a0.xy,h.x);
  vec3 p1=vec3(a0.zw,h.y);
  vec3 p2=vec3(a1.xy,h.z);
  vec3 p3=vec3(a1.zw,h.w);
  vec4 norm=taylorInvSqrt(vec4(dot(p0,p0),dot(p1,p1),dot(p2,p2),dot(p3,p3)));
  p0*=norm.x;p1*=norm.y;p2*=norm.z;p3*=norm.w;
  vec4 m=max(.6-vec4(dot(x0,x0),dot(x1,x1),dot(x2,x2),dot(x3,x3)),0.);
  m=m*m;
  return 42.*dot(m*m,vec4(dot(p0,x0),dot(p1,x1),dot(p2,x2),dot(p3,x3)));
}

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float n1=snoise(vPosition*1.8)*.5+.5;
  float n2=snoise(vPosition*3.2+vec3(5.2,1.3,2.8))*.5+.5;
  float n3=snoise(vPosition*0.9+vec3(9.1,4.7,6.3))*.5+.5;

  float w1=smoothstep(.2,.8,n1);
  float w2=smoothstep(.3,.7,n2);
  float w3=smoothstep(.25,.75,n3);
  float total=w1+w2+w3+.001;
  w1/=total;w2/=total;w3/=total;

  vec3 _color=_color1*w1+_color2*w2+_color3*w3;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function wf(i){let e=i.opacity<.999;return new ve({vertexShader:Sf,fragmentShader:bf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Tf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Ef=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(vViewDir);
  vec3 norm=normalize(vWorldNormal);
  vec3 reflectDir=reflect(-lightDir,norm);

  float fresnel=1.-max(dot(norm,viewDir),0.);
  float fresnelPow=pow(fresnel,2.5);

  vec3 coreColor=_color1*.6+_color2*.4;
  vec3 rimColor=_color2*.4+_color3*.6;
  vec3 glowColor=_color3*.5+_color1*.5;

  vec3 _color=mix(coreColor,rimColor,fresnelPow);
  _color+=glowColor*pow(fresnel,4.)*.5;

  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(fresnel,2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }

  float alpha=mix(opacity*.35,opacity,fresnelPow);

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Af(i){return new ve({vertexShader:Tf,fragmentShader:Ef,wireframe:i.wireframe,lights:!1,transparent:!0,depthWrite:!1,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Cf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Rf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(vViewDir);
  vec3 norm=normalize(vWorldNormal);
  vec3 reflectDir=reflect(-lightDir,norm);

  float fresnel=1.-max(dot(norm,viewDir),0.);

  float angle=dot(norm,lightDir)*.5+.5;

  float shift=fresnel*3.+angle*2.;

  float w1=.5+.5*cos(shift*6.28318);
  float w2=.5+.5*cos(shift*6.28318+2.094);
  float w3=.5+.5*cos(shift*6.28318+4.189);
  float total=w1+w2+w3+.001;
  w1/=total;w2/=total;w3/=total;

  vec3 _color=_color1*w1+_color2*w2+_color3*w3;

  float edgeShift=pow(fresnel,1.5);
  _color=mix(_color,_color.gbr,edgeShift*.4);

  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec*1.3;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(fresnel,2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Pf(i){let e=i.opacity<.999;return new ve({vertexShader:Cf,fragmentShader:Rf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var If=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Df=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float angle=atan(vPosition.z,vPosition.x);
  float twist=angle+vPosition.y*4.5;
  float phase=twist*1.5;
  vec3 weights=.5+.5*vec3(cos(phase),cos(phase-2.09439510239),cos(phase-4.18879020479));
  float total=weights.x+weights.y+weights.z+0.0001;
  weights/=total;
  vec3 _color=_color1*weights.x+_color2*weights.y+_color3*weights.z;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Lf(i){let e=i.opacity<.999;return new ve({vertexShader:If,fragmentShader:Df,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Uf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Nf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;
uniform float uTime;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float t=uTime*.15;

  float p1=sin(vPosition.x*2.5+t*1.3)*cos(vPosition.y*2.8-t*.9)+sin(vPosition.z*2.2+t*1.1);
  float p2=cos(vPosition.y*3.1-t*1.5)*sin(vPosition.z*2.6+t*1.2)+cos(vPosition.x*2.9-t*.8);
  float p3=sin(vPosition.z*2.7+t*1.7)*cos(vPosition.x*3.0-t*1.4)+sin(vPosition.y*2.4+t*1.0);

  float w1=p1*.5+.5;
  float w2=p2*.5+.5;
  float w3=p3*.5+.5;
  float total=w1+w2+w3+.001;
  w1/=total;w2/=total;w3/=total;

  vec3 _color=_color1*w1+_color2*w2+_color3*w3;

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Ff(i){let e=i.opacity<.999;return new ve({vertexShader:Uf,fragmentShader:Nf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0},uTime:{value:0}}})}var kf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var zf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 reflectDir=reflect(-lightDir,vNormal);
  float spec=0.;
  if(shininess>0.){
    float adjustedShininess=max(1.,shininess);
    float specIntensity=shininess/200.;
    spec=pow(max(dot(viewDir,reflectDir),0.),adjustedShininess)*specIntensity;
  }
  vec3 specular=specular_color*spec;

  float t=(vPosition.y+1.)*.5;
  t=clamp(t,0.,1.);

  vec3 _color;
  if(t<.5){
    _color=mix(_color3,_color2,smoothstep(0.,1.,t*2.));
  }else{
    _color=mix(_color2,_color1,smoothstep(0.,1.,(t-.5)*2.));
  }

  vec3 finalColor=clamp(_color+specular,0.,1.);

  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;

  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }

  gl_FragColor=vec4(finalColor,alpha);
}
`;function Of(i){let e=i.opacity<.999;return new ve({vertexShader:kf,fragmentShader:zf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Bf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Hf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vNormal);
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  float w=.55;
  float ndl=dot(norm,lightDir);
  float diff=max((ndl+w)/(1.+w),0.);
  vec3 finalColor=_color1*diff+_color1*.06;
  finalColor=clamp(finalColor,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(norm,viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Vf(i){let e=i.opacity<.999;return new ve({vertexShader:Bf,fragmentShader:Hf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Gf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Wf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vNormal);
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 halfVec=normalize(lightDir+viewDir);
  float NdotL=max(dot(norm,lightDir),0.);
  float NdotH=max(dot(norm,halfVec),0.);
  float sh=max(1.,shininess*2.);
  float spec=pow(NdotH,sh)*(shininess/120.+.15);
  vec3 diff=_color1*NdotL+_color1*.08;
  vec3 finalColor=clamp(diff+specular_color*spec,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(norm,viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Xf(i){let e=i.opacity<.999;return new ve({vertexShader:Gf,fragmentShader:Wf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var qf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`;var Yf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vNormal);
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 viewDir=normalize(-vPosition);
  vec3 halfVec=normalize(lightDir+viewDir);
  float NdotL=max(dot(norm,lightDir),0.);
  float NdotH=max(dot(norm,halfVec),0.);
  float NdotV=max(dot(norm,viewDir),0.);
  float sp=max(1.,shininess*.9);
  float spec=pow(NdotH,sp)*(shininess/90.+.2);
  vec3 specTint=_color1*spec;
  float fr=pow(1.-NdotV,3.2);
  vec3 refl=reflect(-viewDir,norm);
  float g=refl.y*.5+.5;
  vec3 envLo=_color1*.25;
  vec3 envHi=_color1*.95+vec3(.04,.05,.06);
  vec3 envGrad=mix(envLo,envHi,g);
  vec3 finalColor=_color1*NdotL*.18+specTint+envGrad*fr*.55;
  finalColor=clamp(finalColor,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(norm,viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Zf(i){let e=i.opacity<.999;return new ve({vertexShader:qf,fragmentShader:Yf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Kf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var jf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 n=normalize(vWorldNormal);
  vec3 vd=normalize(vViewDir);
  float ndl=dot(n,lightDir);
  float wrap=clamp(ndl*.4+.6,0.,1.);
  float back=clamp(-ndl*.55+.52,0.,1.);
  vec3 warm=vec3(1.,.84,.74);
  vec3 base=_color1*wrap;
  vec3 thru=_color1*warm*back*.7;
  float edge=pow(1.-max(dot(n,vd),0.),2.2);
  vec3 transl=_color1*warm*edge*.45;
  vec3 finalColor=clamp(base+thru+transl,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(n,vd),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function $f(i){return new ve({vertexShader:Kf,fragmentShader:jf,wireframe:i.wireframe,lights:!1,transparent:!0,depthWrite:!1,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Jf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var Qf=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float radial=length(mcUv-vec2(.5,.5))*1.8;
  float facing=pow(max(norm.z,0.),.2);
  float metal=pow(clamp(facing*(1.-radial*.85),0.,1.),.4);
  vec3 dark=vec3(.015,.015,.02)*_color1;
  vec3 bright=vec3(.98,.99,1.)*_color1;
  vec3 chrome=mix(dark,bright,metal);
  chrome=pow(chrome,vec3(.85));
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 reflectDir=reflect(-lightDir,norm);
  float spec=pow(max(dot(viewDir,reflectDir),0.),max(shininess*.35,96.));
  vec3 finalColor=clamp(chrome+specular_color*spec*1.4,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function ep(i){let e=i.opacity<.999;return new ve({vertexShader:Jf,fragmentShader:Qf,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var tp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var ip=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float warmGrad=smoothstep(.2,.8,mcUv.x*.45+mcUv.y*.35+norm.z*.2);
  vec3 warm=vec3(1.,.88,.72);
  vec3 cool=vec3(.72,.78,.88);
  vec3 matcapTone=mix(cool,warm,warmGrad);
  vec3 earthy=vec3(.58,.42,.32);
  vec3 base=_color1*matcapTone;
  base=mix(base,base*earthy+vec3(.08,.05,.03),.22);
  float soft=pow(max(norm.z,0.),1.8)*.35+.65;
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 reflectDir=reflect(-lightDir,norm);
  float spec=0.;
  if(shininess>0.){
    float s=max(1.,shininess*.08);
    spec=pow(max(dot(viewDir,reflectDir),0.),s)*(shininess/800.);
  }
  vec3 finalColor=clamp(base*soft+specular_color*spec,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function np(i){let e=i.opacity<.999;return new ve({vertexShader:tp,fragmentShader:ip,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var sp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var rp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float deep=length(mcUv-vec2(.45,.42))*1.6;
  float innerGlow=exp(-deep*2.2)*.45;
  vec3 deepCol=_color1*.32;
  vec3 brightCol=_color1*vec3(.85,1.05,.92);
  vec3 stone=mix(deepCol,brightCol,pow(max(norm.z,0.),1.4)*.55+.25);
  stone+=vec3(.15,.35,.22)*innerGlow;
  float fresnel=pow(1.-max(dot(norm,viewDir),0.),2.8);
  stone+=vec3(.5,.75,.65)*fresnel*.35;
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 reflectDir=reflect(-lightDir,norm);
  float spec=0.;
  if(shininess>0.){
    float adj=max(1.,shininess*.2);
    spec=pow(max(dot(viewDir,reflectDir),0.),adj)*(shininess/350.);
  }
  vec3 finalColor=clamp(stone+specular_color*spec,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function op(i){let e=i.opacity<.999;return new ve({vertexShader:sp,fragmentShader:rp,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var ap=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var lp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcu=norm.xy*.5+.5;
  float qu=floor(mcu.x*2.);
  float qv=floor(mcu.y*2.);
  float nz=max(norm.z,0.);
  float band=floor(qu*.5+qv*.5+nz*2.99);
  band=clamp(band,0.,2.);
  vec3 sh=_color1*.28;
  vec3 mid=_color1*.58;
  vec3 hi=_color1;
  vec3 finalColor=band<.5?sh:(band<1.5?mid:hi);
  finalColor=clamp(finalColor,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function cp(i){let e=i.opacity<.999;return new ve({vertexShader:ap,fragmentShader:lp,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var hp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var up=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 norm=normalize(vWorldNormal);
  vec3 viewDir=normalize(vViewDir);
  vec2 mcUv=norm.xy*.5+.5;
  float ang=atan(mcUv.y-.5,mcUv.x-.5)+norm.z*.8;
  vec3 rainbow=.5+.5*vec3(cos(ang),cos(ang+2.094),cos(ang+4.189));
  vec3 holo=mix(_color1,rainbow,.65);
  float fresnel=pow(1.-max(dot(norm,viewDir),0.),2.2);
  holo+=vec3(.45,.75,1.)*fresnel*.85;
  vec3 finalColor=clamp(holo,0.,1.);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vNormal),viewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity*mix(.7,1.,fresnel);
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function dp(i){return new ve({vertexShader:hp,fragmentShader:up,wireframe:i.wireframe,lights:!1,transparent:!0,depthWrite:!1,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var fp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var pp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  float ndl=max(dot(normalize(vWorldNormal),lightDir),0.);
  float lit=step(.45,ndl);
  vec3 finalColor=mix(_color1*.4,_color1,lit);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function mp(i){let e=i.opacity<.999;return new ve({vertexShader:fp,fragmentShader:pp,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var gp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var vp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  float nd=max(dot(normalize(vWorldNormal),lightDir),0.);
  float t=clamp(nd*4.,0.,3.999);
  float k0=floor(t);
  float k1=min(k0+1.,3.);
  float w=smoothstep(0.,.2,fract(t));
  vec3 b0=_color1*.3;
  vec3 b1=_color2;
  vec3 b2=mix(_color2,_color1,.6);
  vec3 b3=_color1;
  vec3 c0=mix(mix(mix(b0,b1,step(.5,k0)),b2,step(1.5,k0)),b3,step(2.5,k0));
  vec3 c1=mix(mix(mix(b0,b1,step(.5,k1)),b2,step(1.5,k1)),b3,step(2.5,k1));
  vec3 finalColor=mix(c0,c1,w);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function xp(i){let e=i.opacity<.999;return new ve({vertexShader:gp,fragmentShader:vp,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var yp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var _p=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  float n=max(dot(normalize(vWorldNormal),lightDir),0.);
  float cell=6.;
  vec2 g=mod(gl_FragCoord.xy,cell)-.5*cell;
  float d=length(g);
  float thresh=mix(cell*.48,cell*.1,n);
  float dotMask=step(d,thresh);
  vec3 finalColor=mix(_color2,_color1,dotMask);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function Mp(i){let e=i.opacity<.999;return new ve({vertexShader:yp,fragmentShader:_p,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var Sp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;

void main(){
  vNormal=normalize(normalMatrix*normal);
  vPosition=position;
  vUv=uv;
  vec4 worldPos=modelViewMatrix*vec4(position,1.);
  vWorldNormal=normalize(normalMatrix*normal);
  vViewDir=normalize(-worldPos.xyz);
  gl_Position=projectionMatrix*worldPos;
}
`;var bp=`varying vec3 vNormal;
varying vec3 vPosition;
varying vec2 vUv;
varying vec3 vWorldNormal;
varying vec3 vViewDir;
uniform vec3 _color1;
uniform vec3 _color2;
uniform vec3 _color3;
uniform vec3 lightPosition;
uniform vec3 specular_color;
uniform float shininess;
uniform float opacity;
uniform sampler2D backgroundTexture;
uniform bool useBackgroundTexture;
uniform float lightIntensity;

void main(){
  vec3 lightDir=normalize(lightPosition-vPosition);
  vec3 n=normalize(vWorldNormal);
  vec3 v=normalize(vViewDir);
  float ndl=max(dot(n,lightDir),0.);
  vec3 base=_color1*(.3+.7*ndl);
  float fre=dot(n,v);
  float edge=smoothstep(.2,.55,1.-max(fre,0.));
  vec3 ol=_color1*.1;
  vec3 finalColor=mix(base,ol,edge);
  if(lightIntensity>0.){
    float normalizedIntensity=clamp(lightIntensity/2.5,0.,3.);
    float rim=pow(1.-max(dot(normalize(vWorldNormal),vViewDir),0.),2.);
    vec3 emissionColor=finalColor*(.4+rim*.6);
    finalColor=clamp(finalColor+emissionColor*normalizedIntensity,0.,1.);
  }
  float alpha=opacity;
  if(useBackgroundTexture){
    vec3 backgroundColor=texture2D(backgroundTexture,vUv).rgb;
    finalColor=backgroundColor;
  }
  gl_FragColor=vec4(finalColor,alpha);
}
`;function wp(i){let e=i.opacity<.999;return new ve({vertexShader:Sp,fragmentShader:bp,wireframe:i.wireframe,lights:!1,transparent:e,depthWrite:!e,uniforms:{lightPosition:{value:new P(i.lightPosition.x,i.lightPosition.y,i.lightPosition.z)},shininess:{value:i.shininess},specular_color:{value:new L(16777215)},_color1:{value:new L(i.color1)},_color2:{value:new L(i.color2)},_color3:{value:new L(i.color3)},opacity:{value:i.opacity},backgroundTexture:{value:null},useBackgroundTexture:{value:!1},lightIntensity:{value:0}}})}var KM={radial:Xc,banded:xf,striped:Mf,marble:wf,fresnel:Af,iridescent:Pf,spiral:Lf,plasma:Ff,gradient:Of,matte:Vf,glossy:Xf,metallic:Zf,subsurface:$f,chrome:ep,clay:np,jade:op,"toon-matcap":cp,hologram:dp,flat:mp,stepped:xp,halftone:Mp,outlined:wp};function Tp(i,e){let t=KM[i];return t?t(e):Xc(e)}function pi(i=0,e=1,t=2){return Number((Math.random()*(e-i)+i).toFixed(t))}function pt(){return"#"+Math.floor(Math.random()*16777215).toString(16).padStart(6,"0")}function tr(i=.5){return Math.random()<i}function qc(i){return Math.random().toString().slice(2,i+2)}function Ep(i=12,e=12,t=12){return`${qc(i)}-${qc(e)}-${qc(t)}`}var Ap={spikes:{min:0,max:20,step:.1,digits:2,rMin:.15,rMax:4,default:.2},speed:{min:20,max:50,default:20},processing:{min:.4,max:1,default:.5},resolution:{min:120,max:220,default:180,step:1},skins:{presets:{radial:{wireframe:tr(.1),lightPosition:{x:1e3,y:2500,z:200},shininess:50,color1:pt(),color2:pt(),color3:pt(),opacity:1},banded:{wireframe:tr(.1),lightPosition:{x:800,y:2200,z:300},shininess:45,color1:pt(),color2:pt(),color3:pt(),opacity:1},striped:{wireframe:!1,lightPosition:{x:0,y:500,z:200},shininess:50,opacity:1,color1:"#ff0066",color2:"#00ff66",color3:"#6600ff"},marble:{wireframe:!1,lightPosition:{x:600,y:2e3,z:400},shininess:65,color1:pt(),color2:pt(),color3:pt(),opacity:1},fresnel:{wireframe:!1,lightPosition:{x:500,y:1800,z:500},shininess:120,color1:pt(),color2:pt(),color3:pt(),opacity:.9},iridescent:{wireframe:!1,lightPosition:{x:800,y:2200,z:300},shininess:90,color1:pt(),color2:pt(),color3:pt(),opacity:1},spiral:{wireframe:!1,lightPosition:{x:900,y:2400,z:250},shininess:55,color1:pt(),color2:pt(),color3:pt(),opacity:1},plasma:{wireframe:!1,lightPosition:{x:700,y:2e3,z:350},shininess:40,color1:pt(),color2:pt(),color3:pt(),opacity:1},gradient:{wireframe:!1,lightPosition:{x:500,y:2500,z:200},shininess:70,color1:pt(),color2:pt(),color3:pt(),opacity:1},matte:{wireframe:!1,lightPosition:{x:800,y:2e3,z:400},shininess:10,color1:"#7c8fa6",color2:"#7c8fa6",color3:"#7c8fa6",opacity:1},glossy:{wireframe:!1,lightPosition:{x:1e3,y:2500,z:300},shininess:150,color1:"#e84393",color2:"#e84393",color3:"#e84393",opacity:1},metallic:{wireframe:!1,lightPosition:{x:900,y:2200,z:350},shininess:120,color1:"#c0a060",color2:"#c0a060",color3:"#c0a060",opacity:1},subsurface:{wireframe:!1,lightPosition:{x:600,y:1800,z:500},shininess:30,color1:"#ff7675",color2:"#ff7675",color3:"#ff7675",opacity:.92},chrome:{wireframe:!1,lightPosition:{x:1e3,y:2500,z:200},shininess:180,color1:"#c0c0c0",color2:"#c0c0c0",color3:"#c0c0c0",opacity:1},clay:{wireframe:!1,lightPosition:{x:700,y:2e3,z:400},shininess:25,color1:"#d4a574",color2:"#d4a574",color3:"#d4a574",opacity:1},jade:{wireframe:!1,lightPosition:{x:800,y:2200,z:350},shininess:80,color1:"#2ecc71",color2:"#2ecc71",color3:"#2ecc71",opacity:1},"toon-matcap":{wireframe:!1,lightPosition:{x:900,y:2400,z:250},shininess:40,color1:"#6c5ce7",color2:"#6c5ce7",color3:"#6c5ce7",opacity:1},hologram:{wireframe:!1,lightPosition:{x:600,y:1800,z:500},shininess:100,color1:"#00cec9",color2:"#00cec9",color3:"#00cec9",opacity:.85},flat:{wireframe:!1,lightPosition:{x:800,y:2500,z:200},shininess:20,color1:"#fd79a8",color2:"#fd79a8",color3:"#fd79a8",opacity:1},stepped:{wireframe:!1,lightPosition:{x:800,y:2200,z:300},shininess:30,color1:"#0984e3",color2:"#74b9ff",color3:"#0984e3",opacity:1},halftone:{wireframe:!1,lightPosition:{x:900,y:2400,z:250},shininess:20,color1:"#2d3436",color2:"#dfe6e9",color3:"#2d3436",opacity:1},outlined:{wireframe:!1,lightPosition:{x:700,y:2e3,z:350},shininess:40,color1:"#00b894",color2:"#00b894",color3:"#00b894",opacity:1}}}};var Cp=class{_x=.5;_y=.5;mesh;camera;canvas;_animationId=null;constructor(i,e,t){this.mesh=i,this.camera=e,this.canvas=t}x(i){return this._x=Math.max(0,Math.min(1,i)),this.updatePosition(),this}y(i){return this._y=Math.max(0,Math.min(1,i)),this.updatePosition(),this}getX(){return this._x}getY(){return this._y}set(i,e){return this._x=Math.max(0,Math.min(1,i)),this._y=Math.max(0,Math.min(1,e)),this.updatePosition(),this}reset(){return this._x=.5,this._y=.5,this.updatePosition(),this}animateTo(i,e,t=600){this._animationId!==null&&(cancelAnimationFrame(this._animationId),this._animationId=null);let n=this._x,s=this._y,r=Math.max(0,Math.min(1,i)),o=Math.max(0,Math.min(1,e)),a=performance.now(),l=c=>{let h=c-a,d=Math.min(h/t,1),u=1-Math.pow(1-d,3);this._x=n+(r-n)*u,this._y=s+(o-s)*u,this.updatePosition(),d<1?this._animationId=requestAnimationFrame(l):this._animationId=null};return this._animationId=requestAnimationFrame(l),this}dispose(){this._animationId!==null&&(cancelAnimationFrame(this._animationId),this._animationId=null)}updatePosition(){let i=this.normalizedToWorld(this._x,this._y);this.mesh.position.x=i.x,this.mesh.position.y=i.y}normalizedToWorld(i,e){let t=(this.canvas.clientWidth||this.canvas.width)/(this.canvas.clientHeight||this.canvas.height),n=Math.abs(this.camera.position.z),s=this.camera.fov*(Math.PI/180),r=2*Math.tan(s/2)*n,o=r*t;return{x:(i-.5)*o,y:(e-.5)*r}}refresh(){this.updatePosition()}};var Yc=60;function ll(i){Yc=Number.isFinite(i)&&i>0?i:0}function _i(){let i=0;return(e=typeof performance>"u"?Date.now():performance.now())=>{if(!Yc)return!0;let t=1e3/Yc;return i&&e<i-1.5?!1:(i=i&&e-i<t?i+t:e+t,!0)}}var Rp={POSITION:["byte","byte normalized","unsigned byte","unsigned byte normalized","short","short normalized","unsigned short","unsigned short normalized"],NORMAL:["byte normalized","short normalized"],TANGENT:["byte normalized","short normalized"],TEXCOORD:["byte","byte normalized","unsigned byte","short","short normalized","unsigned short"]},Vn=class{constructor(){this.textureUtils=null,this.pluginCallbacks=[],this.register(function(e){return new Jc(e)}),this.register(function(e){return new Qc(e)}),this.register(function(e){return new nh(e)}),this.register(function(e){return new sh(e)}),this.register(function(e){return new rh(e)}),this.register(function(e){return new oh(e)}),this.register(function(e){return new eh(e)}),this.register(function(e){return new th(e)}),this.register(function(e){return new ih(e)}),this.register(function(e){return new ah(e)}),this.register(function(e){return new lh(e)}),this.register(function(e){return new ch(e)}),this.register(function(e){return new hh(e)}),this.register(function(e){return new uh(e)})}register(e){return this.pluginCallbacks.indexOf(e)===-1&&this.pluginCallbacks.push(e),this}unregister(e){return this.pluginCallbacks.indexOf(e)!==-1&&this.pluginCallbacks.splice(this.pluginCallbacks.indexOf(e),1),this}setTextureUtils(e){return this.textureUtils=e,this}parse(e,t,n,s){let r=new $c,o=[];for(let a=0,l=this.pluginCallbacks.length;a<l;a++)o.push(this.pluginCallbacks[a](r));r.setPlugins(o),r.setTextureUtils(this.textureUtils),r.writeAsync(e,t,s).catch(n)}parseAsync(e,t){let n=this;return new Promise(function(s,r){n.parse(e,s,r,t)})}},je={POINTS:0,LINES:1,LINE_LOOP:2,LINE_STRIP:3,TRIANGLES:4,TRIANGLE_STRIP:5,TRIANGLE_FAN:6,BYTE:5120,UNSIGNED_BYTE:5121,SHORT:5122,UNSIGNED_SHORT:5123,INT:5124,UNSIGNED_INT:5125,FLOAT:5126,ARRAY_BUFFER:34962,ELEMENT_ARRAY_BUFFER:34963,NEAREST:9728,LINEAR:9729,NEAREST_MIPMAP_NEAREST:9984,LINEAR_MIPMAP_NEAREST:9985,NEAREST_MIPMAP_LINEAR:9986,LINEAR_MIPMAP_LINEAR:9987,CLAMP_TO_EDGE:33071,MIRRORED_REPEAT:33648,REPEAT:10497},Zc="KHR_mesh_quantization",Ri={};Ri[Pt]=je.NEAREST;Ri[ma]=je.NEAREST_MIPMAP_NEAREST;Ri[hs]=je.NEAREST_MIPMAP_LINEAR;Ri[_t]=je.LINEAR;Ri[js]=je.LINEAR_MIPMAP_NEAREST;Ri[di]=je.LINEAR_MIPMAP_LINEAR;Ri[vi]=je.CLAMP_TO_EDGE;Ri[Is]=je.REPEAT;Ri[Ds]=je.MIRRORED_REPEAT;var Pp={scale:"scale",position:"translation",quaternion:"rotation",morphTargetInfluences:"weights"},jM=new L,Ip=12,$M=1179937895,JM=2,Dp=8,QM=1313821514,eS=5130562;function yn(i,e){return i.length===e.length&&i.every(function(t,n){return t===e[n]})}function tS(i){return new TextEncoder().encode(i).buffer}function iS(i){return yn(i.elements,[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1])}function nS(i,e,t){let n={min:new Array(i.itemSize).fill(Number.POSITIVE_INFINITY),max:new Array(i.itemSize).fill(Number.NEGATIVE_INFINITY)};for(let s=e;s<e+t;s++)for(let r=0;r<i.itemSize;r++){let o;i.itemSize>4?o=i.array[s*i.itemSize+r]:(r===0?o=i.getX(s):r===1?o=i.getY(s):r===2?o=i.getZ(s):r===3&&(o=i.getW(s)),i.normalized===!0&&(o=Oe.normalize(o,i.array))),n.min[r]=Math.min(n.min[r],o),n.max[r]=Math.max(n.max[r],o)}return n}function Lp(i){return Math.ceil(i/4)*4}function Kc(i,e=0){let t=Lp(i.byteLength);if(t!==i.byteLength){let n=new Uint8Array(t);if(n.set(new Uint8Array(i)),e!==0)for(let s=i.byteLength;s<t;s++)n[s]=e;return n.buffer}return i}function jc(){return typeof document>"u"&&typeof OffscreenCanvas<"u"?new OffscreenCanvas(1,1):document.createElement("canvas")}function sS(i,e){if(typeof OffscreenCanvas<"u"&&i instanceof OffscreenCanvas){let t;return e==="image/jpeg"?t=.92:e==="image/webp"&&(t=.8),i.convertToBlob({type:e,quality:t})}else return new Promise(t=>i.toBlob(t,e))}var $c=class{constructor(){this.plugins=[],this.options={},this.pending=[],this.buffers=[],this.byteOffset=0,this.buffers=[],this.nodeMap=new Map,this.skins=[],this.extensionsUsed={},this.extensionsRequired={},this.uids=new Map,this.uid=0,this.json={asset:{version:"2.0",generator:"THREE.GLTFExporter r187"}},this.cache={meshes:new Map,attributes:new Map,attributesNormalized:new Map,materials:new Map,textures:new Map,images:new Map,normalMaps:new Map},this.textureUtils=null}setPlugins(e){this.plugins=e}setTextureUtils(e){this.textureUtils=e}async writeAsync(e,t,n={}){this.options=Object.assign({binary:!1,trs:!1,onlyVisible:!0,maxTextureSize:1/0,animations:[],includeCustomExtensions:!1,copyright:null},n),this.options.animations.length>0&&(this.options.trs=!0),await this.processInputAsync(e),await Promise.all(this.pending);let s=this,r=s.buffers,o=s.json;n=s.options;let a=s.extensionsUsed,l=s.extensionsRequired,c=new Blob(r,{type:"application/octet-stream"}),h=Object.keys(a),d=Object.keys(l);if(h.length>0&&(o.extensionsUsed=h),d.length>0&&(o.extensionsRequired=d),o.buffers&&o.buffers.length>0&&(o.buffers[0].byteLength=c.size),n.copyright&&(o.asset.copyright=n.copyright),n.binary===!0){let u=new FileReader;u.readAsArrayBuffer(c),u.onloadend=function(){let f=Kc(u.result),g=new DataView(new ArrayBuffer(Dp));g.setUint32(0,f.byteLength,!0),g.setUint32(4,eS,!0);let x=Kc(tS(JSON.stringify(o)),32),m=new DataView(new ArrayBuffer(Dp));m.setUint32(0,x.byteLength,!0),m.setUint32(4,QM,!0);let p=new ArrayBuffer(Ip),y=new DataView(p);y.setUint32(0,$M,!0),y.setUint32(4,JM,!0);let E=Ip+m.byteLength+x.byteLength+g.byteLength+f.byteLength;y.setUint32(8,E,!0);let _=new Blob([p,m,x,g,f],{type:"application/octet-stream"}),T=new FileReader;T.readAsArrayBuffer(_),T.onloadend=function(){t(T.result)}}}else if(o.buffers&&o.buffers.length>0){let u=new FileReader;u.readAsDataURL(c),u.onloadend=function(){let f=u.result;o.buffers[0].uri=f,t(o)}}else t(o)}serializeUserData(e,t){if(Object.keys(e.userData).length===0)return;let n=this.options,s=this.extensionsUsed;try{let r=JSON.parse(JSON.stringify(e.userData));if(n.includeCustomExtensions&&r.gltfExtensions){t.extensions===void 0&&(t.extensions={});for(let o in r.gltfExtensions)t.extensions[o]=r.gltfExtensions[o],s[o]=!0;delete r.gltfExtensions}Object.keys(r).length>0&&(t.extras=r)}catch(r){console.warn("THREE.GLTFExporter: userData of '"+e.name+"' won't be serialized because of JSON.stringify error - "+r.message)}}getUID(e,t=!1){if(this.uids.has(e)===!1){let s=new Map;s.set(!0,this.uid++),s.set(!1,this.uid++),this.uids.set(e,s)}return this.uids.get(e).get(t)}isNormalizedNormalAttribute(e){if(this.cache.attributesNormalized.has(e))return!1;let n=new P;for(let s=0,r=e.count;s<r;s++)if(Math.abs(n.fromBufferAttribute(e,s).length()-1)>5e-4)return!1;return!0}createNormalizedNormalAttribute(e){let t=this.cache;if(t.attributesNormalized.has(e))return t.attributesNormalized.get(e);let n=e.clone(),s=new P;for(let r=0,o=n.count;r<o;r++)s.fromBufferAttribute(n,r),s.x===0&&s.y===0&&s.z===0?s.setX(1):s.normalize(),n.setXYZ(r,s.x,s.y,s.z);return t.attributesNormalized.set(e,n),n}applyTextureTransform(e,t){let n=!1,s={};(t.offset.x!==0||t.offset.y!==0)&&(s.offset=t.offset.toArray(),n=!0),t.rotation!==0&&(s.rotation=t.rotation,n=!0),(t.repeat.x!==1||t.repeat.y!==1)&&(s.scale=t.repeat.toArray(),n=!0),n&&(e.extensions=e.extensions||{},e.extensions.KHR_texture_transform=s,this.extensionsUsed.KHR_texture_transform=!0)}async buildMetalRoughTextureAsync(e,t){if(e===t)return e;function n(f){return f.colorSpace===ci?function(x){return x<.04045?x*.0773993808:Math.pow(x*.9478672986+.0521327014,2.4)}:function(x){return x}}e instanceof Un&&(e=await this.decompressTextureAsync(e)),t instanceof Un&&(t=await this.decompressTextureAsync(t));let s=e?e.image:null,r=t?t.image:null,o=Math.max(s?s.width:0,r?r.width:0),a=Math.max(s?s.height:0,r?r.height:0),l=jc();l.width=o,l.height=a;let c=l.getContext("2d",{willReadFrequently:!0});c.fillStyle="#00ffff",c.fillRect(0,0,o,a);let h=c.getImageData(0,0,o,a);if(s){c.drawImage(s,0,0,o,a);let f=n(e),g=c.getImageData(0,0,o,a).data;for(let x=2;x<g.length;x+=4)h.data[x]=f(g[x]/256)*256}if(r){c.drawImage(r,0,0,o,a);let f=n(t),g=c.getImageData(0,0,o,a).data;for(let x=1;x<g.length;x+=4)h.data[x]=f(g[x]/256)*256}c.putImageData(h,0,0);let u=(e||t).clone();return u.source=new hn(l),u.colorSpace=fi,u.channel=(e||t).channel,e&&t&&e.channel!==t.channel&&console.warn("THREE.GLTFExporter: UV channels for metalnessMap and roughnessMap textures must match."),console.warn("THREE.GLTFExporter: Merged metalnessMap and roughnessMap textures."),u}async buildNormalMapTextureAsync(e,t,n){e instanceof Un&&(e=await this.decompressTextureAsync(e));let s=e.image,r=jc();r.width=s.width,r.height=s.height;let o=r.getContext("2d",{willReadFrequently:!0});o.drawImage(s,0,0,r.width,r.height);let a=o.getImageData(0,0,r.width,r.height),l=a.data;for(let h=0;h<l.length;h+=4)t&&(l[h+0]=255-l[h+0]),n&&(l[h+1]=255-l[h+1]);o.putImageData(a,0,0);let c=e.clone();return c.source=new hn(r),c}async decompressTextureAsync(e,t=1/0){if(this.textureUtils===null)throw new Error("THREE.GLTFExporter: setTextureUtils() must be called to process compressed textures.");return await this.textureUtils.decompress(e,t)}processBuffer(e){let t=this.json,n=this.buffers;return t.buffers||(t.buffers=[{byteLength:0}]),n.push(e),0}processBufferView(e,t,n,s,r){let o=this.json;o.bufferViews||(o.bufferViews=[]);let a;switch(t){case je.BYTE:case je.UNSIGNED_BYTE:a=1;break;case je.SHORT:case je.UNSIGNED_SHORT:a=2;break;default:a=4}let l=e.itemSize*a;r===je.ARRAY_BUFFER&&(l=Math.ceil(l/4)*4);let c=Lp(s*l),h=new DataView(new ArrayBuffer(c)),d=0;for(let g=n;g<n+s;g++){for(let x=0;x<e.itemSize;x++){let m;e.itemSize>4?m=e.array[g*e.itemSize+x]:(x===0?m=e.getX(g):x===1?m=e.getY(g):x===2?m=e.getZ(g):x===3&&(m=e.getW(g)),e.normalized===!0&&(m=Oe.normalize(m,e.array))),t===je.FLOAT?h.setFloat32(d,m,!0):t===je.INT?h.setInt32(d,m,!0):t===je.UNSIGNED_INT?h.setUint32(d,m,!0):t===je.SHORT?h.setInt16(d,m,!0):t===je.UNSIGNED_SHORT?h.setUint16(d,m,!0):t===je.BYTE?h.setInt8(d,m):t===je.UNSIGNED_BYTE&&h.setUint8(d,m),d+=a}d%l!==0&&(d+=l-d%l)}let u={buffer:this.processBuffer(h.buffer),byteOffset:this.byteOffset,byteLength:c};return r!==void 0&&(u.target=r),r===je.ARRAY_BUFFER&&(u.byteStride=l),this.byteOffset+=c,o.bufferViews.push(u),{id:o.bufferViews.length-1,byteLength:0}}processBufferViewImage(e){let t=this,n=t.json;return n.bufferViews||(n.bufferViews=[]),new Promise(function(s){let r=new FileReader;r.readAsArrayBuffer(e),r.onloadend=function(){let o=Kc(r.result),a={buffer:t.processBuffer(o),byteOffset:t.byteOffset,byteLength:o.byteLength};t.byteOffset+=o.byteLength,s(n.bufferViews.push(a)-1)}})}processAccessor(e,t,n,s){let r=this.json,o={1:"SCALAR",2:"VEC2",3:"VEC3",4:"VEC4",9:"MAT3",16:"MAT4"},a;if(e.array.constructor===Float32Array)a=je.FLOAT;else if(e.array.constructor===Int32Array)a=je.INT;else if(e.array.constructor===Uint32Array)a=je.UNSIGNED_INT;else if(e.array.constructor===Int16Array)a=je.SHORT;else if(e.array.constructor===Uint16Array)a=je.UNSIGNED_SHORT;else if(e.array.constructor===Int8Array)a=je.BYTE;else if(e.array.constructor===Uint8Array)a=je.UNSIGNED_BYTE;else throw new Error("THREE.GLTFExporter: Unsupported bufferAttribute component type: "+e.array.constructor.name);if(n===void 0&&(n=0),(s===void 0||s===1/0)&&(s=e.count),s===0)return null;let l=nS(e,n,s),c;t!==void 0&&(c=e===t.index?je.ELEMENT_ARRAY_BUFFER:je.ARRAY_BUFFER);let h=this.processBufferView(e,a,n,s,c),d={bufferView:h.id,byteOffset:h.byteOffset,componentType:a,count:s,max:l.max,min:l.min,type:o[e.itemSize]};return e.normalized===!0&&(d.normalized=!0),r.accessors||(r.accessors=[]),r.accessors.push(d)-1}processImage(e,t,n,s="image/png"){if(e!==null){let r=this,o=r.cache,a=r.json,l=r.options,c=r.pending;o.images.has(e)||o.images.set(e,{});let h=o.images.get(e),d=s+":flipY/"+n.toString();if(h[d]!==void 0)return h[d];a.images||(a.images=[]);let u={mimeType:s},f=jc();f.width=Math.min(e.width,l.maxTextureSize),f.height=Math.min(e.height,l.maxTextureSize);let g=f.getContext("2d",{willReadFrequently:!0});if(n===!0&&(g.translate(0,f.height),g.scale(1,-1)),e.data!==void 0){t!==Ci&&console.error("GLTFExporter: Only RGBAFormat is supported.",t),(e.width>l.maxTextureSize||e.height>l.maxTextureSize)&&console.warn("GLTFExporter: Image size is bigger than maxTextureSize",e);let m=new Uint8ClampedArray(e.height*e.width*4);for(let p=0;p<m.length;p+=4)m[p+0]=e.data[p+0],m[p+1]=e.data[p+1],m[p+2]=e.data[p+2],m[p+3]=e.data[p+3];g.putImageData(new ImageData(m,e.width,e.height),0,0)}else if(typeof HTMLImageElement<"u"&&e instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&e instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&e instanceof ImageBitmap||typeof OffscreenCanvas<"u"&&e instanceof OffscreenCanvas)g.drawImage(e,0,0,f.width,f.height);else throw new Error("THREE.GLTFExporter: Invalid image type. Use HTMLImageElement, HTMLCanvasElement, ImageBitmap or OffscreenCanvas.");l.binary===!0?c.push(sS(f,s).then(m=>r.processBufferViewImage(m)).then(m=>{u.bufferView=m})):u.uri=ks.getDataURL(f,s);let x=a.images.push(u)-1;return h[d]=x,x}else throw new Error("THREE.GLTFExporter: No valid image data found. Unable to process texture.")}processSampler(e){let t=this.json;t.samplers||(t.samplers=[]);let n={magFilter:Ri[e.magFilter],minFilter:Ri[e.minFilter],wrapS:Ri[e.wrapS],wrapT:Ri[e.wrapT]};return t.samplers.push(n)-1}async processTextureAsync(e){let n=this.options,s=this.cache,r=this.json;if(s.textures.has(e))return s.textures.get(e);r.textures||(r.textures=[]),e instanceof Un&&(e=await this.decompressTextureAsync(e,n.maxTextureSize));let o=e.userData.mimeType,a=this.processImage(e.image,e.format,e.flipY,o),l={sampler:this.processSampler(e)};o==="image/webp"?(l.extensions=l.extensions||{},l.extensions.EXT_texture_webp={source:a},this.extensionsUsed.EXT_texture_webp=!0,this.extensionsRequired.EXT_texture_webp=!0):l.source=a,e.name&&(l.name=e.name),await this._invokeAllAsync(async function(h){h.writeTexture&&await h.writeTexture(e,l)});let c=r.textures.push(l)-1;return s.textures.set(e,c),c}async processMaterialAsync(e,t){let n=this.cache,s=this.json,r=t!==void 0&&t.hasAttribute("tangent"),o=e.normalMap?e.uuid+":"+r:e.uuid;if(n.materials.has(o))return n.materials.get(o);if(e.isShaderMaterial)return console.warn("GLTFExporter: THREE.ShaderMaterial not supported."),null;s.materials||(s.materials=[]);let a={pbrMetallicRoughness:{}};e.isMeshStandardMaterial!==!0&&e.isMeshBasicMaterial!==!0&&console.warn("GLTFExporter: Use MeshStandardMaterial or MeshBasicMaterial for best results.");let l=e.color.toArray().concat([e.opacity]);if(yn(l,[1,1,1,1])||(a.pbrMetallicRoughness.baseColorFactor=l),e.isMeshStandardMaterial?(a.pbrMetallicRoughness.metallicFactor=e.metalness,a.pbrMetallicRoughness.roughnessFactor=e.roughness):(a.pbrMetallicRoughness.metallicFactor=0,a.pbrMetallicRoughness.roughnessFactor=1),e.metalnessMap||e.roughnessMap){let h=await this.buildMetalRoughTextureAsync(e.metalnessMap,e.roughnessMap),d={index:await this.processTextureAsync(h),texCoord:h.channel};this.applyTextureTransform(d,h),a.pbrMetallicRoughness.metallicRoughnessTexture=d}if(e.map){let h={index:await this.processTextureAsync(e.map),texCoord:e.map.channel};this.applyTextureTransform(h,e.map),a.pbrMetallicRoughness.baseColorTexture=h}if(e.emissive){let h=e.emissive;if(Math.max(h.r,h.g,h.b)>0&&(a.emissiveFactor=e.emissive.toArray()),e.emissiveMap){let u={index:await this.processTextureAsync(e.emissiveMap),texCoord:e.emissiveMap.channel};this.applyTextureTransform(u,e.emissiveMap),a.emissiveTexture=u}}if(e.normalMap){let h=e.normalScale,d=h.x<0,u=r?h.y<0:h.y>0,f=e.normalMap;if(d||u){n.normalMaps.has(e.normalMap)===!1&&n.normalMaps.set(e.normalMap,{});let x=n.normalMaps.get(e.normalMap),m=`${d}:${u}`;x[m]===void 0&&(x[m]=await this.buildNormalMapTextureAsync(e.normalMap,d,u)),f=x[m]}let g={index:await this.processTextureAsync(f),texCoord:e.normalMap.channel};Math.abs(h.x)!==1&&(g.scale=Math.abs(h.x)),this.applyTextureTransform(g,e.normalMap),a.normalTexture=g}if(e.aoMap){let h={index:await this.processTextureAsync(e.aoMap),texCoord:e.aoMap.channel};e.aoMapIntensity!==1&&(h.strength=e.aoMapIntensity),this.applyTextureTransform(h,e.aoMap),a.occlusionTexture=h}e.transparent?a.alphaMode="BLEND":e.alphaTest>0&&(a.alphaMode="MASK",a.alphaCutoff=e.alphaTest),e.side===Wt&&(a.doubleSided=!0),e.name!==""&&(a.name=e.name),this.serializeUserData(e,a),await this._invokeAllAsync(async function(h){h.writeMaterialAsync&&await h.writeMaterialAsync(e,a)});let c=s.materials.push(a)-1;return n.materials.set(o,c),c}async processMeshAsync(e){let t=this.cache,n=this.json,s=[e.geometry.uuid];if(Array.isArray(e.material))for(let _=0,T=e.material.length;_<T;_++)s.push(e.material[_].uuid);else s.push(e.material.uuid);let r=s.join(":");if(t.meshes.has(r))return t.meshes.get(r);let o=e.geometry,a;e.isLineSegments?a=je.LINES:e.isLineLoop?a=je.LINE_LOOP:e.isLine?a=je.LINE_STRIP:e.isPoints?a=je.POINTS:a=e.material.wireframe?je.LINES:je.TRIANGLES;let l={},c={},h=[],d=[],u={uv:"TEXCOORD_0",uv1:"TEXCOORD_1",uv2:"TEXCOORD_2",uv3:"TEXCOORD_3",color:"COLOR_0",skinWeight:"WEIGHTS_0",skinIndex:"JOINTS_0"},f=o.getAttribute("normal");f!==void 0&&!this.isNormalizedNormalAttribute(f)&&(console.warn("THREE.GLTFExporter: Creating normalized normal attribute from the non-normalized one."),o.setAttribute("normal",this.createNormalizedNormalAttribute(f)));let g=null;for(let _ in o.attributes){if(_.slice(0,5)==="morph")continue;let T=o.attributes[_];if(_=u[_]||_.toUpperCase(),!/^(POSITION|NORMAL|TANGENT|TEXCOORD_\d+|COLOR_\d+|JOINTS_\d+|WEIGHTS_\d+)$/.test(_)&&!_.startsWith("_")&&(_="_"+_),t.attributes.has(this.getUID(T))){c[_]=t.attributes.get(this.getUID(T));continue}g=null;let v=T.array;_==="JOINTS_0"&&!(v instanceof Uint16Array)&&!(v instanceof Uint8Array)?(console.warn('GLTFExporter: Attribute "skinIndex" converted to type UNSIGNED_SHORT.'),g=Vn.Utils.toTypedBufferAttribute(T,Uint16Array)):(v instanceof Uint32Array||v instanceof Int32Array)&&!_.startsWith("_")&&(console.warn(`GLTFExporter: Attribute "${_}" converted to type FLOAT.`),g=Vn.Utils.toTypedBufferAttribute(T,Float32Array));let S=this.processAccessor(g||T,o);S!==null&&(_.startsWith("_")||this.detectMeshQuantization(_,T),c[_]=S,t.attributes.set(this.getUID(T),S))}if(f!==void 0&&o.setAttribute("normal",f),Object.keys(c).length===0)return null;if(e.morphTargetInfluences!==void 0&&e.morphTargetInfluences.length>0){let _=[],T=[],w={};if(e.morphTargetDictionary!==void 0)for(let v in e.morphTargetDictionary)w[e.morphTargetDictionary[v]]=v;for(let v=0;v<e.morphTargetInfluences.length;++v){let S={},I=!1;for(let R in o.morphAttributes){if(R!=="position"&&R!=="normal"){I||(console.warn("GLTFExporter: Only POSITION and NORMAL morph are supported."),I=!0);continue}let U=o.morphAttributes[R][v],F=R.toUpperCase(),O=o.attributes[R];if(t.attributes.has(this.getUID(U,!0))){S[F]=t.attributes.get(this.getUID(U,!0));continue}let C=U.clone();if(!o.morphTargetsRelative)for(let k=0,X=U.count;k<X;k++)for(let H=0;H<U.itemSize;H++)H===0&&C.setX(k,U.getX(k)-O.getX(k)),H===1&&C.setY(k,U.getY(k)-O.getY(k)),H===2&&C.setZ(k,U.getZ(k)-O.getZ(k)),H===3&&C.setW(k,U.getW(k)-O.getW(k));S[F]=this.processAccessor(C,o),t.attributes.set(this.getUID(O,!0),S[F])}d.push(S),_.push(e.morphTargetInfluences[v]),e.morphTargetDictionary!==void 0&&T.push(w[v])}l.weights=_,T.length>0&&(l.extras={},l.extras.targetNames=T)}let x=Array.isArray(e.material);if(x&&o.groups.length===0)return null;let m=!1;if(x&&o.index===null){let _=[];for(let T=0,w=o.attributes.position.count;T<w;T++)_[T]=T;o.setIndex(_),m=!0}let p=x?e.material:[e.material],y=x?o.groups:[{materialIndex:0,start:void 0,count:void 0}];for(let _=0,T=y.length;_<T;_++){let w={mode:a,attributes:c};if(this.serializeUserData(o,w),d.length>0&&(w.targets=d),o.index!==null){let S=this.getUID(o.index);(y[_].start!==void 0||y[_].count!==void 0)&&(S+=":"+y[_].start+":"+y[_].count),t.attributes.has(S)?w.indices=t.attributes.get(S):(w.indices=this.processAccessor(o.index,o,y[_].start,y[_].count),t.attributes.set(S,w.indices)),w.indices===null&&delete w.indices}let v=await this.processMaterialAsync(p[y[_].materialIndex],o);v!==null&&(w.material=v),h.push(w)}m===!0&&o.setIndex(null),l.primitives=h,n.meshes||(n.meshes=[]),await this._invokeAllAsync(function(_){_.writeMesh&&_.writeMesh(e,l)});let E=n.meshes.push(l)-1;return t.meshes.set(r,E),E}detectMeshQuantization(e,t){if(this.extensionsUsed[Zc])return;let n;switch(t.array.constructor){case Int8Array:n="byte";break;case Uint8Array:n="unsigned byte";break;case Int16Array:n="short";break;case Uint16Array:n="unsigned short";break;default:return}t.normalized&&(n+=" normalized");let s=e.split("_",1)[0];Rp[s]&&Rp[s].includes(n)&&(this.extensionsUsed[Zc]=!0,this.extensionsRequired[Zc]=!0)}processCamera(e){let t=this.json;t.cameras||(t.cameras=[]);let n=e.isOrthographicCamera,s={type:n?"orthographic":"perspective"};return n?s.orthographic={xmag:e.right,ymag:e.top,zfar:e.far<=0?.001:e.far,znear:e.near<0?0:e.near}:s.perspective={aspectRatio:e.aspect,yfov:Oe.degToRad(e.fov),zfar:e.far<=0?.001:e.far,znear:e.near<0?0:e.near},e.name!==""&&(s.name=e.type),t.cameras.push(s)-1}processAnimation(e,t){let n=this.json,s=this.nodeMap;n.animations||(n.animations=[]),e=Vn.Utils.mergeMorphTargetTracks(e.clone(),t);let r=e.tracks,o=[],a=[];for(let c=0;c<r.length;++c){let h=r[c],d=ht.parseTrackName(h.name),u=ht.findNode(t,d.nodeName),f=Pp[d.propertyName];if(d.objectName==="bones"&&(u.isSkinnedMesh===!0?u=u.skeleton.getBoneByName(d.objectIndex):u=void 0),!u||!f){console.warn('THREE.GLTFExporter: Could not export animation track "%s".',h.name);continue}let g=1,x=h.values.length/h.times.length;f===Pp.morphTargetInfluences&&(x/=u.morphTargetInfluences.length);let m;h.createInterpolant.isInterpolantFactoryMethodGLTFCubicSpline===!0?(m="CUBICSPLINE",x/=3):h.getInterpolation()===ss?m="STEP":m="LINEAR",a.push({input:this.processAccessor(new He(h.times,g)),output:this.processAccessor(new He(h.values,x)),interpolation:m}),o.push({sampler:a.length-1,target:{node:s.get(u),path:f}})}let l={name:e.name||"clip_"+n.animations.length,samplers:a,channels:o};return this.serializeUserData(e,l),n.animations.push(l),n.animations.length-1}processSkin(e){let t=this.json,n=this.nodeMap,s=t.nodes[n.get(e)],r=e.skeleton;if(r===void 0)return null;let o=e.skeleton.bones[0];if(o===void 0)return null;let a=[],l=new Float32Array(r.bones.length*16),c=new rt;for(let d=0;d<r.bones.length;++d)a.push(n.get(r.bones[d])),c.copy(r.boneInverses[d]),c.multiply(e.bindMatrix).toArray(l,d*16);return t.skins===void 0&&(t.skins=[]),t.skins.push({inverseBindMatrices:this.processAccessor(new He(l,16)),joints:a,skeleton:n.get(o)}),s.skin=t.skins.length-1}async processNodeAsync(e){let t=this.json,n=this.options,s=this.nodeMap;if(t.nodes||(t.nodes=[]),e.pivot!==null)return await this._processNodeWithPivotAsync(e);let r={};if(n.trs){let a=e.quaternion.toArray(),l=e.position.toArray(),c=e.scale.toArray();yn(a,[0,0,0,1])||(r.rotation=a),yn(l,[0,0,0])||(r.translation=l),yn(c,[1,1,1])||(r.scale=c)}else e.matrixAutoUpdate&&e.updateMatrix(),iS(e.matrix)===!1&&(r.matrix=e.matrix.elements);if(e.name!==""&&(r.name=String(e.name)),this.serializeUserData(e,r),e.isMesh||e.isLine||e.isPoints){let a=await this.processMeshAsync(e);a!==null&&(r.mesh=a)}else e.isCamera&&(r.camera=this.processCamera(e));e.isSkinnedMesh&&this.skins.push(e);let o=t.nodes.push(r)-1;if(s.set(e,o),e.children.length>0){let a=[];for(let l=0,c=e.children.length;l<c;l++){let h=e.children[l];if(h.visible||n.onlyVisible===!1){let d=await this.processNodeAsync(h);d!==null&&a.push(d)}}a.length>0&&(r.children=a)}return await this._invokeAllAsync(function(a){a.writeNode&&a.writeNode(e,r)}),o}async _processNodeWithPivotAsync(e){let t=this.json,n=this.options,s=this.nodeMap,r=e.pivot,o={},a=e.quaternion.toArray(),l=[e.position.x+r.x,e.position.y+r.y,e.position.z+r.z],c=e.scale.toArray();yn(a,[0,0,0,1])||(o.rotation=a),yn(l,[0,0,0])||(o.translation=l),yn(c,[1,1,1])||(o.scale=c),o.extras={pivot:r.toArray()},e.name!==""&&(o.name=String(e.name)),this.serializeUserData(e,o);let h=t.nodes.push(o)-1;s.set(e,h);let d={},u=[-r.x,-r.y,-r.z];if(yn(u,[0,0,0])||(d.translation=u),e.isMesh||e.isLine||e.isPoints){let x=await this.processMeshAsync(e);x!==null&&(d.mesh=x)}else e.isCamera&&(d.camera=this.processCamera(e));e.isSkinnedMesh&&this.skins.push(e);let g=[t.nodes.push(d)-1];if(e.children.length>0){let x=[];for(let m=0,p=e.children.length;m<p;m++){let y=e.children[m];if(y.visible||n.onlyVisible===!1){let E=await this.processNodeAsync(y);E!==null&&x.push(E)}}x.length>0&&(d.children=x)}return o.children=g,await this._invokeAllAsync(function(x){x.writeNode&&x.writeNode(e,o)}),h}async processSceneAsync(e){let t=this.json,n=this.options;t.scenes||(t.scenes=[],t.scene=0);let s={};e.name!==""&&(s.name=e.name),t.scenes.push(s);let r=[];for(let o=0,a=e.children.length;o<a;o++){let l=e.children[o];if(l.visible||n.onlyVisible===!1){let c=await this.processNodeAsync(l);c!==null&&r.push(c)}}r.length>0&&(s.nodes=r),this.serializeUserData(e,s)}async processObjectsAsync(e){let t=new Cn;t.name="AuxScene";for(let n=0;n<e.length;n++)t.children.push(e[n]);await this.processSceneAsync(t)}async processInputAsync(e){let t=this.options;e=e instanceof Array?e:[e],await this._invokeAllAsync(function(s){s.beforeParse&&s.beforeParse(e)});let n=[];for(let s=0;s<e.length;s++)e[s]instanceof Cn?await this.processSceneAsync(e[s]):n.push(e[s]);n.length>0&&await this.processObjectsAsync(n);for(let s=0;s<this.skins.length;++s)this.processSkin(this.skins[s]);if(e.length===1)for(let s=0;s<t.animations.length;++s)this.processAnimation(t.animations[s],e[0]);else for(let s=0;s<e.length;s++){let r=t.animations[s]||[];for(let o=0;o<r.length;++o)this.processAnimation(r[o],e[s])}await this._invokeAllAsync(function(s){s.afterParse&&s.afterParse(e)})}async _invokeAllAsync(e){for(let t=0,n=this.plugins.length;t<n;t++)await e(this.plugins[t])}},Jc=class{constructor(e){this.writer=e,this.name="KHR_lights_punctual"}writeNode(e,t){if(!e.isLight)return;if(!e.isDirectionalLight&&!e.isPointLight&&!e.isSpotLight){console.warn("THREE.GLTFExporter: Only directional, point, and spot lights are supported.",e);return}let n=this.writer,s=n.json,r=n.extensionsUsed,o={};e.name&&(o.name=e.name),o.color=e.color.toArray(),o.intensity=e.intensity,e.isDirectionalLight?o.type="directional":e.isPointLight?(o.type="point",e.distance>0&&(o.range=e.distance)):e.isSpotLight&&(o.type="spot",e.distance>0&&(o.range=e.distance),o.spot={},o.spot.innerConeAngle=(1-e.penumbra)*e.angle,o.spot.outerConeAngle=e.angle),e.decay!==void 0&&e.decay!==2&&console.warn("THREE.GLTFExporter: Light decay may be lost. glTF is physically-based, and expects light.decay=2."),e.target&&(e.target.parent!==e||e.target.position.x!==0||e.target.position.y!==0||e.target.position.z!==-1)&&console.warn("THREE.GLTFExporter: Light direction may be lost. For best results, make light.target a child of the light with position 0,0,-1."),r[this.name]||(s.extensions=s.extensions||{},s.extensions[this.name]={lights:[]},r[this.name]=!0);let a=s.extensions[this.name].lights;a.push(o),t.extensions=t.extensions||{},t.extensions[this.name]={light:a.length-1}}},Qc=class{constructor(e){this.writer=e,this.name="KHR_materials_unlit"}async writeMaterialAsync(e,t){if(!e.isMeshBasicMaterial)return;let s=this.writer.extensionsUsed;t.extensions=t.extensions||{},t.extensions[this.name]={},s[this.name]=!0,t.pbrMetallicRoughness.metallicFactor=0,t.pbrMetallicRoughness.roughnessFactor=.9}},eh=class{constructor(e){this.writer=e,this.name="KHR_materials_clearcoat"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.clearcoat===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.clearcoatFactor=e.clearcoat,e.clearcoatMap){let o={index:await n.processTextureAsync(e.clearcoatMap),texCoord:e.clearcoatMap.channel};n.applyTextureTransform(o,e.clearcoatMap),r.clearcoatTexture=o}if(r.clearcoatRoughnessFactor=e.clearcoatRoughness,e.clearcoatRoughnessMap){let o={index:await n.processTextureAsync(e.clearcoatRoughnessMap),texCoord:e.clearcoatRoughnessMap.channel};n.applyTextureTransform(o,e.clearcoatRoughnessMap),r.clearcoatRoughnessTexture=o}if(e.clearcoatNormalMap){let o={index:await n.processTextureAsync(e.clearcoatNormalMap),texCoord:e.clearcoatNormalMap.channel};e.clearcoatNormalScale.x!==1&&(o.scale=e.clearcoatNormalScale.x),n.applyTextureTransform(o,e.clearcoatNormalMap),r.clearcoatNormalTexture=o}t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},th=class{constructor(e){this.writer=e,this.name="KHR_materials_dispersion"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.dispersion===0)return;let s=this.writer.extensionsUsed,r={};r.dispersion=e.dispersion,t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},ih=class{constructor(e){this.writer=e,this.name="KHR_materials_iridescence"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.iridescence===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.iridescenceFactor=e.iridescence,e.iridescenceMap){let o={index:await n.processTextureAsync(e.iridescenceMap),texCoord:e.iridescenceMap.channel};n.applyTextureTransform(o,e.iridescenceMap),r.iridescenceTexture=o}if(r.iridescenceIor=e.iridescenceIOR,r.iridescenceThicknessMinimum=e.iridescenceThicknessMinimum,r.iridescenceThicknessMaximum=e.iridescenceThicknessMaximum,e.iridescenceThicknessMap){let o={index:await n.processTextureAsync(e.iridescenceThicknessMap),texCoord:e.iridescenceThicknessMap.channel};n.applyTextureTransform(o,e.iridescenceThicknessMap),r.iridescenceThicknessTexture=o}t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},nh=class{constructor(e){this.writer=e,this.name="KHR_materials_transmission"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.transmission===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.transmissionFactor=e.transmission,e.transmissionMap){let o={index:await n.processTextureAsync(e.transmissionMap),texCoord:e.transmissionMap.channel};n.applyTextureTransform(o,e.transmissionMap),r.transmissionTexture=o}t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},sh=class{constructor(e){this.writer=e,this.name="KHR_materials_volume"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.transmission===0)return;let n=this.writer,s=n.extensionsUsed,r={};if(r.thicknessFactor=e.thickness,e.thicknessMap){let o={index:await n.processTextureAsync(e.thicknessMap),texCoord:e.thicknessMap.channel};n.applyTextureTransform(o,e.thicknessMap),r.thicknessTexture=o}e.attenuationDistance!==1/0&&(r.attenuationDistance=e.attenuationDistance),r.attenuationColor=e.attenuationColor.toArray(),t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},rh=class{constructor(e){this.writer=e,this.name="KHR_materials_ior"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.ior===1.5)return;let s=this.writer.extensionsUsed,r={};r.ior=e.ior,t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},oh=class{constructor(e){this.writer=e,this.name="KHR_materials_specular"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.specularIntensity===1&&e.specularColor.equals(jM)&&!e.specularIntensityMap&&!e.specularColorMap)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.specularIntensityMap){let o={index:await n.processTextureAsync(e.specularIntensityMap),texCoord:e.specularIntensityMap.channel};n.applyTextureTransform(o,e.specularIntensityMap),r.specularTexture=o}if(e.specularColorMap){let o={index:await n.processTextureAsync(e.specularColorMap),texCoord:e.specularColorMap.channel};n.applyTextureTransform(o,e.specularColorMap),r.specularColorTexture=o}r.specularFactor=e.specularIntensity,r.specularColorFactor=e.specularColor.toArray(),t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},ah=class{constructor(e){this.writer=e,this.name="KHR_materials_sheen"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.sheen==0)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.sheenRoughnessMap){let o={index:await n.processTextureAsync(e.sheenRoughnessMap),texCoord:e.sheenRoughnessMap.channel};n.applyTextureTransform(o,e.sheenRoughnessMap),r.sheenRoughnessTexture=o}if(e.sheenColorMap){let o={index:await n.processTextureAsync(e.sheenColorMap),texCoord:e.sheenColorMap.channel};n.applyTextureTransform(o,e.sheenColorMap),r.sheenColorTexture=o}r.sheenRoughnessFactor=e.sheenRoughness,r.sheenColorFactor=e.sheenColor.toArray(),t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},lh=class{constructor(e){this.writer=e,this.name="KHR_materials_anisotropy"}async writeMaterialAsync(e,t){if(!e.isMeshPhysicalMaterial||e.anisotropy==0)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.anisotropyMap){let o={index:await n.processTextureAsync(e.anisotropyMap)};n.applyTextureTransform(o,e.anisotropyMap),r.anisotropyTexture=o}r.anisotropyStrength=e.anisotropy,r.anisotropyRotation=e.anisotropyRotation,t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},ch=class{constructor(e){this.writer=e,this.name="KHR_materials_emissive_strength"}async writeMaterialAsync(e,t){if(!e.isMeshStandardMaterial||e.emissiveIntensity===1)return;let s=this.writer.extensionsUsed,r={};r.emissiveStrength=e.emissiveIntensity,t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},hh=class{constructor(e){this.writer=e,this.name="EXT_materials_bump"}async writeMaterialAsync(e,t){if(!e.isMeshStandardMaterial||e.bumpScale===1&&!e.bumpMap)return;let n=this.writer,s=n.extensionsUsed,r={};if(e.bumpMap){let o={index:await n.processTextureAsync(e.bumpMap),texCoord:e.bumpMap.channel};n.applyTextureTransform(o,e.bumpMap),r.bumpTexture=o}r.bumpFactor=e.bumpScale,t.extensions=t.extensions||{},t.extensions[this.name]=r,s[this.name]=!0}},uh=class{constructor(e){this.writer=e,this.name="EXT_mesh_gpu_instancing"}writeNode(e,t){if(!e.isInstancedMesh)return;let n=this.writer,s=e,r=new Float32Array(s.count*3),o=new Float32Array(s.count*4),a=new Float32Array(s.count*3),l=new rt,c=new P,h=new ui,d=new P;for(let f=0;f<s.count;f++)s.getMatrixAt(f,l),l.decompose(c,h,d),c.toArray(r,f*3),h.toArray(o,f*4),d.toArray(a,f*3);let u={TRANSLATION:n.processAccessor(new He(r,3)),ROTATION:n.processAccessor(new He(o,4)),SCALE:n.processAccessor(new He(a,3))};s.instanceColor&&(u._COLOR_0=n.processAccessor(s.instanceColor)),t.extensions=t.extensions||{},t.extensions[this.name]={attributes:u},n.extensionsUsed[this.name]=!0,n.extensionsRequired[this.name]=!0}};Vn.Utils={insertKeyframe:function(i,e){let n=i.getValueSize(),s=new i.TimeBufferType(i.times.length+1),r=new i.ValueBufferType(i.values.length+n),o=i.createInterpolant(new i.ValueBufferType(n)),a;if(i.times.length===0){s[0]=e;for(let l=0;l<n;l++)r[l]=0;a=0}else if(e<i.times[0]){if(Math.abs(i.times[0]-e)<.001)return 0;s[0]=e,s.set(i.times,1),r.set(o.evaluate(e),0),r.set(i.values,n),a=0}else if(e>i.times[i.times.length-1]){if(Math.abs(i.times[i.times.length-1]-e)<.001)return i.times.length-1;s[s.length-1]=e,s.set(i.times,0),r.set(i.values,0),r.set(o.evaluate(e),i.values.length),a=s.length-1}else for(let l=0;l<i.times.length;l++){if(Math.abs(i.times[l]-e)<.001)return l;if(i.times[l]<e&&i.times[l+1]>e){s.set(i.times.slice(0,l+1),0),s[l+1]=e,s.set(i.times.slice(l+1),l+2),r.set(i.values.slice(0,(l+1)*n),0),r.set(o.evaluate(e),(l+1)*n),r.set(i.values.slice((l+1)*n),(l+2)*n),a=l+1;break}}return i.times=s,i.values=r,a},mergeMorphTargetTracks:function(i,e){let t=[],n={},s=i.tracks;for(let r=0;r<s.length;++r){let o=s[r],a=ht.parseTrackName(o.name),l=ht.findNode(e,a.nodeName);if(a.propertyName!=="morphTargetInfluences"||a.propertyIndex===void 0){t.push(o);continue}if(o.createInterpolant!==o.InterpolantFactoryMethodDiscrete&&o.createInterpolant!==o.InterpolantFactoryMethodLinear){if(o.createInterpolant.isInterpolantFactoryMethodGLTFCubicSpline)throw new Error("THREE.GLTFExporter: Cannot merge tracks with glTF CUBICSPLINE interpolation.");console.warn("THREE.GLTFExporter: Morph target interpolation mode not yet supported. Using LINEAR instead."),o=o.clone(),o.setInterpolation(Ls)}let c=l.morphTargetInfluences.length,h=l.morphTargetDictionary[a.propertyIndex];if(h===void 0)throw new Error("THREE.GLTFExporter: Morph target name not found: "+a.propertyIndex);let d;if(n[l.uuid]===void 0){d=o.clone();let f=new d.ValueBufferType(c*d.times.length);for(let g=0;g<d.times.length;g++)f[g*c+h]=d.values[g];d.name=(a.nodeName||"")+".morphTargetInfluences",d.values=f,n[l.uuid]=d,t.push(d);continue}let u=o.createInterpolant(new o.ValueBufferType(1));d=n[l.uuid];for(let f=0;f<d.times.length;f++)d.values[f*c+h]=u.evaluate(d.times[f]);for(let f=0;f<o.times.length;f++){let g=this.insertKeyframe(d,o.times[f]);d.values[g*c+h]=o.values[f]}}return i.tracks=t,i},toTypedBufferAttribute:function(i,e){let t=new He(new e(i.count*i.itemSize),i.itemSize,!1);if(!i.normalized&&!i.isInterleavedBufferAttribute)return t.array.set(i.array),t;for(let n=0,s=i.count;n<s;n++)for(let r=0;r<i.itemSize;r++)t.setComponent(n,r,i.getComponent(n,r));return t}};var Up=class{options;mesh;config=Ap;currentSkin;skins=new Map;animationFrameId=null;disposed=!1;displacement=null;lastFrameTime=0;lights=null;lightIntensity=0;touchPoints=[];clickEnabled=!1;cursorFollowEnabled=!1;cursorFollowSensitivity=1;pointerTarget={x:0,y:0};hasPointerInput=!1;pointerCleanup=null;touchStrength=1;touchDuration=1100;maxTouchPoints=5;onConversationToggle;onClick;onDoubleClick;onRightClick;onDoubleRightClick;lastRightClickTime=0;rightClickTimeout=null;isListening=!1;listeningTransition=0;isThinking=!1;thinkingTimeout=null;thinkingStartTime=0;thinkingTransition=0;thinkingDuration=1e4;transitionSpeed=.05;spikes={x:.2,y:.2,z:.2};amplitude={x:.8,y:.8,z:.8};time={x:1,y:1,z:1};rotation={x:0,y:0,z:0};prevMeshX=0;prevMeshY=0;smoothVelocityX=0;smoothVelocityY=0;liquidPhysics={velocityX:0,velocityY:0,stretch:.6};audioEffects={bassSpike:.55,midSpike:.58,highSpike:.35,enabled:!0,reactivity:1.45,sensitivity:.075,breathing:.035,responseSpeed:.65,transientBoost:.24,spikeDensity:1.18,rotateWhilePlaying:!0};colors={x:"#ff0000",y:"#00ff00",z:"#0000ff"};opacity=1;baseScale=3.2;dna="";backgroundTexture=null;glassModeEnabled=!1;position;constructor(i){this.options=i;let e=i.skin??"radial";this.currentSkin=e,this.initializeSkins(i.colors);let t=this.getSkinConfig(e);i.colors?this.colors={x:i.colors.x,y:i.colors.y,z:i.colors.z}:"color1"in t&&(this.colors={x:t.color1,y:t.color2,z:t.color3}),this.opacity=t.opacity??1,this.updateMaterialOpacity(this.opacity);let n=Hc(i.resolution||this.config.resolution.default),s=this.skins.get(this.currentSkin)??this.skins.get("radial");if(!s)throw new Error("No blob skin materials available");this.mesh=new Xe(n,s),this.updateMaterialOpacity(this.opacity),this.updateLightIntensityUniforms(),i.displacementWorker!==!1&&(this.displacement=lf.create(this.mesh,ff)),this.position=new Cp(this.mesh,i.camera,i.renderer.domElement),i.spikes&&this.setSpikes(i.spikes.x,i.spikes.y,i.spikes.z),i.time&&this.setTime(i.time.x,i.time.y,i.time.z),i.rotation&&(this.rotation=i.rotation),i.shininess!==void 0&&this.setShininess(i.shininess),i.wireframe!==void 0&&this.setWireframe(i.wireframe),i.cursorFollow&&(this.setCursorFollowSensitivity(i.cursorFollow.sensitivity??1),this.setCursorFollowEnabled(i.cursorFollow.enabled??!1)),this.startAnimation()}getSkinConfig(i){let e=this.config.skins.presets[i];return e||this.config.skins.presets.radial}initializeSkins(i){let e=["radial","banded","striped","marble","fresnel","iridescent","spiral","plasma","gradient","matte","glossy","metallic","subsurface","chrome","clay","jade","toon-matcap","hologram","flat","stepped","halftone","outlined"],t=n=>i?{...n,color1:i.x,color2:i.y,color3:i.z}:n;for(let n of e){let s=this.getSkinConfig(n),r=Tp(n,t(s));this.applyBackgroundTextureToMaterial(r),this.skins.set(n,r)}}applyBackgroundTextureToMaterial(i){i.uniforms&&(Object.prototype.hasOwnProperty.call(i.uniforms,"backgroundTexture")&&(i.uniforms.backgroundTexture.value=this.backgroundTexture),Object.prototype.hasOwnProperty.call(i.uniforms,"useBackgroundTexture")&&(i.uniforms.useBackgroundTexture.value=!!this.backgroundTexture),this.applyGlassModeState(i),i.needsUpdate=!0)}applyBackgroundTextureToAllSkins(){this.skins.forEach(i=>this.applyBackgroundTextureToMaterial(i)),this.mesh&&this.applyBackgroundTextureToMaterial(this.mesh.material)}setBackgroundTexture(i){this.backgroundTexture=i,this.applyBackgroundTextureToAllSkins(),this.updateLightIntensityUniforms()}setGlassMode(i){this.glassModeEnabled!==i&&(this.glassModeEnabled=i,this.applyGlassModeStateToAllMaterials())}applyGlassModeState(i){i&&(this.glassModeEnabled?(i.stencilWrite=!0,i.stencilRef=1,i.stencilFunc=$r,i.stencilFuncMask=255,i.stencilWriteMask=255,i.stencilFail=an,i.stencilZFail=an,i.stencilZPass=Ja,i.depthWrite=!0):(i.stencilWrite=!1,i.stencilRef=0,i.stencilFunc=$r,i.stencilFuncMask=255,i.stencilWriteMask=255,i.stencilFail=an,i.stencilZFail=an,i.stencilZPass=Ja,i.depthWrite=!i.transparent),i.needsUpdate=!0)}applyGlassModeStateToAllMaterials(){this.skins.forEach(i=>this.applyGlassModeState(i)),this.mesh&&this.applyGlassModeState(this.mesh.material)}startAnimation(){let i=_i(),e=t=>{if(this.disposed||(this.animationFrameId=requestAnimationFrame(e),!i(t)))return;let n=performance.now(),s=this.lastFrameTime===0?1:Math.min((n-this.lastFrameTime)/(1e3/60),3);this.lastFrameTime=n;let r=this.transitionSpeed*s;this.isListening?this.listeningTransition=Math.min(1,this.listeningTransition+r):this.listeningTransition=Math.max(0,this.listeningTransition-r),this.isThinking?this.thinkingTransition=Math.min(1,this.thinkingTransition+r):this.thinkingTransition=Math.max(0,this.thinkingTransition-r);let o=this.mesh.position.x,a=this.mesh.position.y,l=o-this.prevMeshX,c=a-this.prevMeshY,h=Math.min(1,.15*s);this.smoothVelocityX+=(l-this.smoothVelocityX)*h,this.smoothVelocityY+=(c-this.smoothVelocityY)*h,this.liquidPhysics.velocityX=this.smoothVelocityX,this.liquidPhysics.velocityY=this.smoothVelocityY,this.prevMeshX=o,this.prevMeshY=a;let d=this.options.audio.getAnalyser();if(d){let g=this.options.audio.getFrequencyData(),x=this.isThinking?(Date.now()-this.thinkingStartTime)/this.thinkingDuration:0,m=this.displacement,p;if(m?.active){let{frame:_,audioActive:T}=Wc(this.mesh,g,d,this.spikes.x,this.spikes.y,this.spikes.z,this.amplitude.x,this.amplitude.y,this.amplitude.z,this.time.x,this.time.y,this.time.z,this.baseScale,this.touchPoints,this.listeningTransition,this.thinkingTransition,x,this.audioEffects,this.liquidPhysics);m.submit(_),p=T}else p=af(this.mesh,g,d,this.spikes.x,this.spikes.y,this.spikes.z,this.amplitude.x,this.amplitude.y,this.amplitude.z,this.time.x,this.time.y,this.time.z,this.baseScale,this.touchPoints,this.listeningTransition,this.thinkingTransition,x,this.audioEffects,this.liquidPhysics);let y=this.audioEffects.rotateWhilePlaying??!0,E=(p&&!y?0:p?.4:1)*s;this.mesh.rotation.x+=this.rotation.x*E,this.mesh.rotation.y+=this.rotation.y*E,this.mesh.rotation.z+=this.rotation.z*E}else this.mesh.rotation.x+=this.rotation.x*s,this.mesh.rotation.y+=this.rotation.y*s,this.mesh.rotation.z+=this.rotation.z*s;if(this.cursorFollowEnabled){let g=Math.sin(performance.now()*25e-5)*.08,x=Math.cos(performance.now()*2e-4)*.04,m=this.cursorFollowSensitivity,p=this.hasPointerInput?Math.PI/2+this.pointerTarget.y*1.1*m:Math.PI/2+g,y=this.hasPointerInput?this.pointerTarget.x*.55*m:x,E=Math.min(1,.08*s);this.mesh.rotation.y+=(p-this.mesh.rotation.y)*E,this.mesh.rotation.x+=(y-this.mesh.rotation.x)*E}let u=Date.now();this.touchPoints=this.touchPoints.filter(g=>u-g.startTime<g.duration);let f=this.mesh.material;f.uniforms?.uTime&&(f.uniforms.uTime.value=performance.now()*.001),this.options.renderer.render(this.options.scene,this.options.camera),this.options.onAfterRender?.()};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null),this.lastFrameTime=0}getMesh(){return this.mesh}setSkin(i){let e=this.skins.get(i);if(e){let t=this.mesh.material,n=t.uniforms?.shininess?.value||50,s=t.wireframe;this.currentSkin=i,this.mesh.material=e,this.applyBackgroundTextureToMaterial(e),e.uniforms?.opacity&&(e.uniforms.opacity.value=this.opacity),this.updateMaterialOpacity(this.opacity),this.setColor("x",this.colors.x),this.setColor("y",this.colors.y),this.setColor("z",this.colors.z),e.uniforms.shininess&&(e.uniforms.shininess.value=n),e.wireframe=s,this.updateLightIntensityUniforms()}}getCurrentSkin(){return this.currentSkin}getCurrentSkinType(){return this.currentSkin}getSpikes(){return{...this.spikes}}setSpikes(i,e,t){this.spikes={x:i,y:e,z:t}}getAmplitude(){return{...this.amplitude}}isClickInteractionEnabled(){return this.clickEnabled}setAmplitude(i,e,t){this.amplitude={x:i,y:e,z:t}}getTime(){return{...this.time}}setTime(i,e,t){this.time={x:i,y:e,z:t}}getRotation(){return{...this.rotation}}setRotation(i,e,t){this.rotation={x:i,y:e,z:t}}setCursorFollowEnabled(i){this.cursorFollowEnabled=i,i?this.bindPointerTracking():(this.unbindPointerTracking(),this.hasPointerInput=!1)}getCursorFollowEnabled(){return this.cursorFollowEnabled}setCursorFollowSensitivity(i){this.cursorFollowSensitivity=Math.max(.1,Math.min(2.5,i))}getCursorFollowSensitivity(){return this.cursorFollowSensitivity}getColors(){return{...this.colors}}setColors(i,e,t){this.setColor("x",i),this.setColor("y",e),this.setColor("z",t)}setColor(i,e){this.colors[i]=e;let t={x:"_color1",y:"_color2",z:"_color3"};this.skins.forEach(n=>{let s=n,r=t[i];s?.uniforms?.[r]&&(s.uniforms[r].value=new L(e))}),this.updateLightColors()}getOpacity(){return this.opacity}setOpacity(i){let e=Math.max(0,Math.min(1,i));this.opacity=e,this.updateMaterialOpacity(e)}updateMaterialOpacity(i){let e=i<.999;if(this.skins.forEach(t=>{let n=t;n.uniforms?.opacity&&(n.uniforms.opacity.value=i),n.transparent=e,n.depthWrite=!e,n.opacity=i,n.needsUpdate=!0}),this.mesh){let t=this.mesh.material;t.uniforms?.opacity&&(t.uniforms.opacity.value=i),t.transparent=e,t.depthWrite=!e,t.opacity=i,t.needsUpdate=!0}}isDisplacementOffMainThread(){return this.displacement?.active??!1}setResolution(i){let e=Hc(i);this.mesh.geometry.dispose(),this.mesh.geometry=e}getScale(){return this.baseScale}setScale(i){nt.info("BlobXyz.setScale called with:",i),this.baseScale=i,nt.info("Base scale set to:",this.baseScale)}getWireframe(){return this.mesh.material.wireframe}setWireframe(i){this.mesh.material.wireframe=i}getShininess(){return this.mesh.material.uniforms.shininess?.value||0}setShininess(i){let e=this.mesh.material;e.uniforms.shininess&&(e.uniforms.shininess.value=i)}setLightIntensity(i){this.lightIntensity=i,i>0?(this.lights||this.initializeLights(),this.lights&&(this.lights.x.intensity=i,this.lights.y.intensity=i,this.lights.z.intensity=i)):this.lights&&(this.lights.x.intensity=0,this.lights.y.intensity=0,this.lights.z.intensity=0),this.updateLightIntensityUniforms()}setLightPosition(i,e,t){let n=s=>{s.uniforms&&Object.prototype.hasOwnProperty.call(s.uniforms,"lightPosition")&&(s.uniforms.lightPosition.value.x=i,s.uniforms.lightPosition.value.y=e,s.uniforms.lightPosition.value.z=t,s.needsUpdate=!0)};this.skins.forEach(n),this.mesh&&n(this.mesh.material)}getLightPosition(){let i=this.mesh.material;if(i.uniforms.lightPosition){let e=i.uniforms.lightPosition.value;return{x:e.x,y:e.y,z:e.z}}return{x:1e3,y:2500,z:200}}setTouchStrength(i){this.touchStrength=i}getTouchStrength(){return this.touchStrength}setTouchDuration(i){this.touchDuration=i}getTouchDuration(){return this.touchDuration}setMaxTouchPoints(i){this.maxTouchPoints=i}getMaxTouchPoints(){return this.maxTouchPoints}setTransitionSpeed(i){this.transitionSpeed=i}getTransitionSpeed(){return this.transitionSpeed}setThinkingDuration(i){this.thinkingDuration=i}getThinkingDuration(){return this.thinkingDuration}setClickCallback(i){this.onClick=i}triggerPulse(){this.touchPoints.length>=this.maxTouchPoints&&this.touchPoints.shift(),this.touchPoints.push({position:this.mesh.position.clone(),strength:this.touchStrength,startTime:Date.now(),duration:this.touchDuration})}setRightClickCallback(i){this.onRightClick=i}setDoubleRightClickCallback(i){this.onDoubleRightClick=i}initializeLights(){let i=new rs(new L(this.colors.x).getHex(),this.lightIntensity,10),e=new rs(new L(this.colors.y).getHex(),this.lightIntensity,10),t=new rs(new L(this.colors.z).getHex(),this.lightIntensity,10);i.position.set(3,0,0),e.position.set(0,3,0),t.position.set(0,0,3),this.options.scene.add(i),this.options.scene.add(e),this.options.scene.add(t),this.lights={x:i,y:e,z:t}}updateLightColors(){this.lights&&(this.lights.x.color.setHex(new L(this.colors.x).getHex()),this.lights.y.color.setHex(new L(this.colors.y).getHex()),this.lights.z.color.setHex(new L(this.colors.z).getHex()))}updateLightIntensityUniforms(){let i=e=>{e.uniforms&&Object.prototype.hasOwnProperty.call(e.uniforms,"lightIntensity")&&(e.uniforms.lightIntensity.value=this.lightIntensity,e.needsUpdate=!0)};this.skins.forEach(i),this.mesh&&i(this.mesh.material)}bindPointerTracking(){if(this.pointerCleanup||typeof window>"u")return;let i=t=>{let n=t.clientX/window.innerWidth*2-1,s=t.clientY/window.innerHeight*2-1;this.pointerTarget.x=Math.max(-1,Math.min(1,s)),this.pointerTarget.y=Math.max(-1,Math.min(1,n)),this.hasPointerInput=!0},e=()=>{this.hasPointerInput=!1};window.addEventListener("pointermove",i,{passive:!0}),window.addEventListener("pointerleave",e,{passive:!0}),this.pointerCleanup=()=>{window.removeEventListener("pointermove",i),window.removeEventListener("pointerleave",e),this.pointerCleanup=null}}unbindPointerTracking(){this.pointerCleanup?.()}setRandomBlob(){this.dna=Ep(),this.spikes={x:pi(this.config.spikes.rMin,this.config.spikes.rMax,this.config.spikes.digits),y:pi(this.config.spikes.rMin,this.config.spikes.rMax,this.config.spikes.digits),z:pi(this.config.spikes.rMin,this.config.spikes.rMax,this.config.spikes.digits)},this.amplitude={x:pi(.3,1.2,1),y:pi(.3,1.2,1),z:pi(.3,1.2,1)},this.time={x:pi(.5,10,1),y:pi(.5,10,1),z:pi(.5,10,1)},tr()?this.rotation={x:pi(0,.01,3),y:pi(0,.01,3),z:pi(0,.01,3)}:this.rotation={x:0,y:0,z:0};let i=pi(this.config.resolution.min,this.config.resolution.max);this.setResolution(i),this.setColors(pt(),pt(),pt()),this.setShininess(pi(1,200,1)),this.setWireframe(tr(.1))}exportGLTF(){new Vn().parse(this.options.scene,i=>{let e=new globalThis.Blob([i],{type:"model/gltf-binary"}),t=document.createElement("a");t.href=URL.createObjectURL(e),t.download="kwami-blob.glb",t.click()},i=>{nt.error("Failed to export GLTF:",i)},{binary:!0})}enableClickInteraction(){if(this.clickEnabled)return;this.clickEnabled=!0;let i=this.options.renderer.domElement,e=new as,t=new oe,n=!1,s={x:0,y:0},r=async d=>{let u=i.getBoundingClientRect();t.x=(d.clientX-u.left)/u.width*2-1,t.y=-((d.clientY-u.top)/u.height)*2+1,e.setFromCamera(t,this.options.camera);let f=e.intersectObject(this.mesh);if(f.length>0){let g=f[0];if(g.point)if(this.onClick)await this.onClick();else{let x=this.mesh.worldToLocal(g.point.clone());this.touchPoints.length>=this.maxTouchPoints&&this.touchPoints.shift(),this.touchPoints.push({position:x,strength:this.touchStrength,startTime:Date.now(),duration:this.touchDuration})}}},o=async d=>{d.preventDefault();let u=i.getBoundingClientRect();t.x=(d.clientX-u.left)/u.width*2-1,t.y=-((d.clientY-u.top)/u.height)*2+1,e.setFromCamera(t,this.options.camera),e.intersectObject(this.mesh).length>0&&(this.onDoubleClick?await this.onDoubleClick():this.onConversationToggle?await this.onConversationToggle():this.isListening?this.stopListening():await this.startListening())},a=async d=>{d.preventDefault();let u=i.getBoundingClientRect();if(t.x=(d.clientX-u.left)/u.width*2-1,t.y=-((d.clientY-u.top)/u.height)*2+1,e.setFromCamera(t,this.options.camera),e.intersectObject(this.mesh).length>0){let f=Date.now(),g=300;f-this.lastRightClickTime<g?(this.rightClickTimeout&&(clearTimeout(this.rightClickTimeout),this.rightClickTimeout=null),this.onDoubleRightClick&&await this.onDoubleRightClick()):this.rightClickTimeout=window.setTimeout(async()=>{this.onRightClick&&await this.onRightClick(),this.rightClickTimeout=null},g),this.lastRightClickTime=f}},l=d=>{d.button!==2&&(n=!0,s={x:d.clientX,y:d.clientY})},c=d=>{if(!n)return;let u=d.clientX-s.x,f=d.clientY-s.y;this.mesh.rotation.y+=u*.01,this.mesh.rotation.x+=f*.01;let g=(Math.abs(u)>Math.abs(f)?u:-f)*.005;this.mesh.rotation.z+=g,s={x:d.clientX,y:d.clientY}},h=()=>{n=!1};i.addEventListener("click",r),i.addEventListener("dblclick",o),i.addEventListener("contextmenu",a),i.addEventListener("mousedown",l),i.addEventListener("mousemove",c),i.addEventListener("mouseup",h),i.addEventListener("mouseleave",h),this._clickHandler=r,this._dblClickHandler=o,this._contextMenuHandler=a,this._mouseDownHandler=l,this._mouseMoveHandler=c,this._mouseUpHandler=h}disableClickInteraction(){if(!this.clickEnabled)return;this.clickEnabled=!1;let i=this.options.renderer.domElement,e=this;e._clickHandler&&(i.removeEventListener("click",e._clickHandler),delete e._clickHandler),e._dblClickHandler&&(i.removeEventListener("dblclick",e._dblClickHandler),delete e._dblClickHandler),e._contextMenuHandler&&(i.removeEventListener("contextmenu",e._contextMenuHandler),delete e._contextMenuHandler),e._mouseDownHandler&&(i.removeEventListener("mousedown",e._mouseDownHandler),delete e._mouseDownHandler),e._mouseMoveHandler&&(i.removeEventListener("mousemove",e._mouseMoveHandler),delete e._mouseMoveHandler),e._mouseUpHandler&&(i.removeEventListener("mouseup",e._mouseUpHandler),i.removeEventListener("mouseleave",e._mouseUpHandler),delete e._mouseUpHandler),this.rightClickTimeout&&(clearTimeout(this.rightClickTimeout),this.rightClickTimeout=null),this.isListening&&this.stopListening(),this.touchPoints=[]}async startListening(){try{await this.options.audio.startMicrophoneListening(),this.isListening=!0,nt.debug("Started listening to microphone")}catch(i){throw nt.error("Failed to start listening:",i),i}}stopListening(){this.options.audio.stopMicrophoneListening(),this.isListening=!1,nt.info("\u{1F507} Stopped listening to microphone")}startThinking(){this.thinkingTimeout!==null&&clearTimeout(this.thinkingTimeout),this.isThinking=!0,this.thinkingStartTime=Date.now(),nt.info(`\u{1F914} Started thinking mode (${this.thinkingDuration/1e3}s)`),this.thinkingTimeout=window.setTimeout(()=>{this.stopThinking()},this.thinkingDuration)}stopThinking(){this.thinkingTimeout!==null&&(clearTimeout(this.thinkingTimeout),this.thinkingTimeout=null),this.isThinking=!1,nt.info("\u{1F4AD} Stopped thinking mode")}dispose(){this.disposed||(this.disposed=!0,this.unbindPointerTracking(),this.disableClickInteraction(),this.stopThinking(),this.stopAnimation(),this.displacement?.dispose(),this.displacement=null,this.position.dispose(),this.options.scene.remove(this.mesh),this.mesh.geometry.dispose(),this.skins.forEach(i=>i.dispose()),this.skins.clear(),this.backgroundTexture&&(this.backgroundTexture.dispose(),this.backgroundTexture=null),this.lights&&(this.options.scene.remove(this.lights.x),this.options.scene.remove(this.lights.y),this.options.scene.remove(this.lights.z),this.lights=null))}};var cl={classic:{colors:{hot:"#ffffff",mid1:"#ff7733",mid2:"#ff4477",mid3:"#7744ff",outer:"#4477ff"}},fire:{colors:{hot:"#ffffff",mid1:"#ffcc00",mid2:"#ff6600",mid3:"#ff3300",outer:"#990000"},effects:{bloomIntensity:1}},ice:{colors:{hot:"#ffffff",mid1:"#aaffff",mid2:"#66ccff",mid3:"#3399ff",outer:"#0066cc"},effects:{bloomIntensity:.9}},nebula:{colors:{hot:"#ffccff",mid1:"#ff66ff",mid2:"#cc33ff",mid3:"#6633cc",outer:"#330066"},effects:{bloomIntensity:1,chromaticAberration:.008}},void:{colors:{hot:"#666666",mid1:"#444444",mid2:"#333333",mid3:"#222222",outer:"#111111"},effects:{bloomIntensity:.4,lensingStrength:.18}}};function rS(){return{scheme:"classic"}}function oS(){return{radius:1.3,blackHoleRadius:1.3,eventHorizonRadius:1.3*1.05,glowIntensity:1,pulseSpeed:2.5}}function aS(){return{innerRadius:.2,outerRadius:8,tiltAngle:Math.PI/3,flowSpeed:.22,noiseScale:2.5,density:1.3}}function lS(){return cl.classic.colors}function cS(){return{count:2e4,fieldRadius:2e3,twinkleSpeed:2.5}}function hS(){return{autoRotate:!1,autoRotateSpeed:.1,diskRotationSpeed:.005,starsRotationSpeed:.003}}function uS(){return{bloomIntensity:.8,bloomThreshold:.8,bloomRadius:.7,lensingStrength:.12,lensingRadius:.3,chromaticAberration:.005}}function dS(){return{enabled:!0,reactivity:1,bassDiskGlow:.5,midDiskSpeed:.3,highStarTwinkle:.4,smoothing:.8}}function Np(){return{colorScheme:rS(),core:oS(),disk:aS(),colors:lS(),stars:cS(),animation:hS(),effects:uS(),audioEffects:dS(),scale:1}}function dh(i){return cl[i]?.colors??cl.classic.colors}function fh(i){return cl[i]?.effects??{}}var fS=`
  varying vec2 vUv;
  varying float vRadius;
  varying float vAngle;
  
  void main() {
    vUv = uv;
    vRadius = length(position.xy);
    vAngle = atan(position.y, position.x);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,pS=`
  uniform float uTime;
  uniform vec3 uColorHot;
  uniform vec3 uColorMid1;
  uniform vec3 uColorMid2;
  uniform vec3 uColorMid3;
  uniform vec3 uColorOuter;
  uniform float uNoiseScale;
  uniform float uFlowSpeed;
  uniform float uDensity;
  uniform float uInnerRadius;
  uniform float uOuterRadius;
  uniform float uAudioBass;
  uniform float uAudioMid;

  varying vec2 vUv;
  varying float vRadius;
  varying float vAngle;

  // Simplex noise functions
  vec3 mod289(vec3 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
  vec4 mod289(vec4 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
  vec4 permute(vec4 x) { return mod289(((x*34.0)+1.0)*x); }
  vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }
  
  float snoise(vec3 v) {
    const vec2 C = vec2(1.0/6.0, 1.0/3.0);
    const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
    vec3 i = floor(v + dot(v, C.yyy));
    vec3 x0 = v - i + dot(i, C.xxx);
    vec3 g = step(x0.yzx, x0.xyz);
    vec3 l = 1.0 - g;
    vec3 i1 = min(g.xyz, l.zxy);
    vec3 i2 = max(g.xyz, l.zxy);
    vec3 x1 = x0 - i1 + C.xxx;
    vec3 x2 = x0 - i2 + C.yyy;
    vec3 x3 = x0 - D.yyy;
    i = mod289(i);
    vec4 p = permute(permute(permute(
              i.z + vec4(0.0, i1.z, i2.z, 1.0))
            + i.y + vec4(0.0, i1.y, i2.y, 1.0))
            + i.x + vec4(0.0, i1.x, i2.x, 1.0));
    float n_ = 0.142857142857;
    vec3 ns = n_ * D.wyz - D.xzx;
    vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
    vec4 x_ = floor(j * ns.z);
    vec4 y_ = floor(j - 7.0 * x_);
    vec4 x = x_ * ns.x + ns.yyyy;
    vec4 y = y_ * ns.x + ns.yyyy;
    vec4 h = 1.0 - abs(x) - abs(y);
    vec4 b0 = vec4(x.xy, y.xy);
    vec4 b1 = vec4(x.zw, y.zw);
    vec4 s0 = floor(b0) * 2.0 + 1.0;
    vec4 s1 = floor(b1) * 2.0 + 1.0;
    vec4 sh = -step(h, vec4(0.0));
    vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
    vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;
    vec3 p0 = vec3(a0.xy, h.x);
    vec3 p1 = vec3(a0.zw, h.y);
    vec3 p2 = vec3(a1.xy, h.z);
    vec3 p3 = vec3(a1.zw, h.w);
    vec4 norm = taylorInvSqrt(vec4(dot(p0,p0), dot(p1,p1), dot(p2,p2), dot(p3,p3)));
    p0 *= norm.x; p1 *= norm.y; p2 *= norm.z; p3 *= norm.w;
    vec4 m = max(0.6 - vec4(dot(x0,x0), dot(x1,x1), dot(x2,x2), dot(x3,x3)), 0.0);
    m = m * m;
    return 42.0 * dot(m*m, vec4(dot(p0,x0), dot(p1,x1), dot(p2,x2), dot(p3,x3)));
  }

  void main() {
    float normalizedRadius = smoothstep(uInnerRadius, uOuterRadius, vRadius);
    
    // Spiral pattern with audio influence on speed
    float audioSpeedMod = 1.0 + uAudioMid * 0.5;
    float spiral = vAngle * 3.0 - (1.0 / (normalizedRadius + 0.1)) * 2.0;
    vec2 noiseUv = vec2(
      vUv.x + uTime * uFlowSpeed * audioSpeedMod * (2.0 / (vRadius * 0.3 + 1.0)) + sin(spiral) * 0.1,
      vUv.y * 0.8 + cos(spiral) * 0.1
    );
    
    // Multi-octave noise
    float noiseVal1 = snoise(vec3(noiseUv * uNoiseScale, uTime * 0.15));
    float noiseVal2 = snoise(vec3(noiseUv * uNoiseScale * 3.0 + 0.8, uTime * 0.22));
    float noiseVal3 = snoise(vec3(noiseUv * uNoiseScale * 6.0 + 1.5, uTime * 0.3));
    
    float noiseVal = (noiseVal1 * 0.45 + noiseVal2 * 0.35 + noiseVal3 * 0.2);
    noiseVal = (noiseVal + 1.0) * 0.5;
    
    // Color gradient based on radius
    vec3 color = uColorOuter;
    color = mix(color, uColorMid3, smoothstep(0.0, 0.25, normalizedRadius));
    color = mix(color, uColorMid2, smoothstep(0.2, 0.55, normalizedRadius));
    color = mix(color, uColorMid1, smoothstep(0.5, 0.75, normalizedRadius));
    color = mix(color, uColorHot, smoothstep(0.7, 0.95, normalizedRadius));
    
    color *= (0.5 + noiseVal * 1.0);
    
    // Brightness with audio bass influence
    float audioGlow = 1.0 + uAudioBass * 0.8;
    float brightness = pow(1.0 - normalizedRadius, 1.0) * 3.5 * audioGlow + 0.5;
    brightness *= (0.3 + noiseVal * 2.2);
    
    // Pulse animation
    float pulse = sin(uTime * 1.8 + normalizedRadius * 12.0 + vAngle * 2.0) * 0.15 + 0.85;
    brightness *= pulse;
    
    // Alpha with density
    float alpha = uDensity * (0.2 + noiseVal * 0.9);
    alpha *= smoothstep(0.0, 0.15, normalizedRadius);
    alpha *= (1.0 - smoothstep(0.85, 1.0, normalizedRadius));
    alpha = clamp(alpha, 0.0, 1.0);

    gl_FragColor = vec4(color * brightness, alpha);
  }
`,mS=`
  uniform float uTime;
  uniform float uPixelRatio;
  uniform float uTwinkleSpeed;
  uniform float uAudioHigh;
  
  attribute float size;
  attribute float twinkle;
  
  varying vec3 vColor;
  varying float vTwinkle;
  
  void main() {
    vColor = color;
    float audioTwinkle = 1.0 + uAudioHigh * 0.5;
    vTwinkle = sin(uTime * uTwinkleSpeed * audioTwinkle + twinkle) * 0.5 + 0.5;
    
    vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
    gl_PointSize = size * uPixelRatio * (300.0 / -mvPosition.z);
    gl_Position = projectionMatrix * mvPosition;
  }
`,gS=`
  varying vec3 vColor;
  varying float vTwinkle;
  
  void main() {
    float dist = distance(gl_PointCoord, vec2(0.5));
    if (dist > 0.5) discard;
    
    float alpha = 1.0 - smoothstep(0.0, 0.5, dist);
    alpha *= (0.2 + vTwinkle * 0.8);
    
    gl_FragColor = vec4(vColor, alpha);
  }
`,vS=`
  varying vec3 vNormal;
  varying vec3 vPosition;
  
  void main() {
    vNormal = normalize(normalMatrix * normal);
    vPosition = position;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,xS=`
  uniform float uTime;
  uniform vec3 uCameraPosition;
  uniform float uGlowIntensity;
  uniform float uPulseSpeed;
  uniform float uAudioBass;
  
  varying vec3 vNormal;
  varying vec3 vPosition;
  
  void main() {
    vec3 viewDirection = normalize(uCameraPosition - vPosition);
    float fresnel = 1.0 - abs(dot(vNormal, viewDirection));
    fresnel = pow(fresnel, 2.5);
    
    vec3 glowColor = vec3(1.0, 0.4, 0.1);
    float audioGlow = 1.0 + uAudioBass * 0.5;
    float pulse = sin(uTime * uPulseSpeed) * 0.15 + 0.85;
    
    gl_FragColor = vec4(glowColor * fresnel * pulse * uGlowIntensity * audioGlow, fresnel * 0.4);
  }
`,Fp={uniforms:{tDiffuse:{value:null},blackHoleScreenPos:{value:new oe(.5,.5)},lensingStrength:{value:.12},lensingRadius:{value:.3},aspectRatio:{value:1},chromaticAberration:{value:.005}},vertexShader:`
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
    }
  `,fragmentShader:`
    uniform sampler2D tDiffuse;
    uniform vec2 blackHoleScreenPos;
    uniform float lensingStrength;
    uniform float lensingRadius;
    uniform float aspectRatio;
    uniform float chromaticAberration;
    
    varying vec2 vUv;
    
    void main() {
      vec2 screenPos = vUv;
      vec2 toCenter = screenPos - blackHoleScreenPos;
      toCenter.x *= aspectRatio;
      float dist = length(toCenter);
      
      float distortionAmount = lensingStrength / (dist * dist + 0.003);
      distortionAmount = clamp(distortionAmount, 0.0, 0.7);
      float falloff = smoothstep(lensingRadius, lensingRadius * 0.3, dist);
      distortionAmount *= falloff;
      
      vec2 offset = normalize(toCenter) * distortionAmount;
      offset.x /= aspectRatio;
      
      vec2 distortedUvR = screenPos - offset * (1.0 + chromaticAberration);
      vec2 distortedUvG = screenPos - offset;
      vec2 distortedUvB = screenPos - offset * (1.0 - chromaticAberration);
      
      float r = texture2D(tDiffuse, distortedUvR).r;
      float g = texture2D(tDiffuse, distortedUvG).g;
      float b = texture2D(tDiffuse, distortedUvB).b;
      
      gl_FragColor = vec4(r, g, b, 1.0);
    }
  `};function kp(i,e,t,n,s,r){return{uTime:{value:0},uColorHot:{value:new L(t.hot)},uColorMid1:{value:new L(t.mid1)},uColorMid2:{value:new L(t.mid2)},uColorMid3:{value:new L(t.mid3)},uColorOuter:{value:new L(t.outer)},uNoiseScale:{value:s},uFlowSpeed:{value:n},uDensity:{value:r},uInnerRadius:{value:i},uOuterRadius:{value:e},uAudioBass:{value:0},uAudioMid:{value:0}}}function zp(i){return new ve({uniforms:i,vertexShader:fS,fragmentShader:pS,transparent:!0,side:Wt,depthWrite:!1,blending:Lt})}function Op(i,e){return{uTime:{value:0},uPixelRatio:{value:i},uTwinkleSpeed:{value:e},uAudioHigh:{value:0}}}function Bp(i){return new ve({uniforms:i,vertexShader:mS,fragmentShader:gS,transparent:!0,vertexColors:!0,blending:Lt,depthWrite:!1})}function Hp(i,e,t){return{uTime:{value:0},uCameraPosition:{value:t.clone()},uGlowIntensity:{value:i},uPulseSpeed:{value:e},uAudioBass:{value:0}}}function Vp(i){return new ve({uniforms:i,vertexShader:vS,fragmentShader:xS,transparent:!0,blending:Lt,side:Zt})}function ph(i,e){i.uColorHot.value.set(e.hot),i.uColorMid1.value.set(e.mid1),i.uColorMid2.value.set(e.mid2),i.uColorMid3.value.set(e.mid3),i.uColorOuter.value.set(e.outer)}var ir={name:"CopyShader",uniforms:{tDiffuse:{value:null},opacity:{value:1}},vertexShader:`

		varying vec2 vUv;

		void main() {

			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		uniform float opacity;

		uniform sampler2D tDiffuse;

		varying vec2 vUv;

		void main() {

			vec4 texel = texture2D( tDiffuse, vUv );
			gl_FragColor = opacity * texel;


		}`};var Pi=class{constructor(){this.isPass=!0,this.enabled=!0,this.needsSwap=!0,this.clear=!1,this.renderToScreen=!1}setSize(){}render(){console.error("THREE.Pass: .render() must be implemented in derived pass.")}dispose(){}},yS=new os(-1,1,1,-1,0,1),mh=class extends ut{constructor(){super(),this.setAttribute("position",new Ke([-1,3,0,-1,-1,0,3,-1,0],3)),this.setAttribute("uv",new Ke([0,2,0,0,2,0],2))}},_S=new mh,Gn=class{constructor(e){this._mesh=new Xe(_S,e)}dispose(){this._mesh.geometry.dispose()}render(e){e.render(this._mesh,yS)}get material(){return this._mesh.material}set material(e){this._mesh.material=e}};var Wn=class extends Pi{constructor(e,t="tDiffuse"){super(),this.textureID=t,this.uniforms=null,this.material=null,e instanceof ve?(this.uniforms=e.uniforms,this.material=e):e&&(this.uniforms=xn.clone(e.uniforms),this.material=new ve({name:e.name!==void 0?e.name:"unspecified",defines:Object.assign({},e.defines),uniforms:this.uniforms,vertexShader:e.vertexShader,fragmentShader:e.fragmentShader})),this._fsQuad=new Gn(this.material)}render(e,t,n){this.uniforms[this.textureID]&&(this.uniforms[this.textureID].value=n.texture),this._fsQuad.material=this.material,this.renderToScreen?(e.setRenderTarget(null),this._fsQuad.render(e)):(e.setRenderTarget(t),this.clear&&e.clear(e.autoClearColor,e.autoClearDepth,e.autoClearStencil),this._fsQuad.render(e))}dispose(){this.material.dispose(),this._fsQuad.dispose()}};var io=class extends Pi{constructor(e,t){super(),this.scene=e,this.camera=t,this.clear=!0,this.needsSwap=!1,this.inverse=!1}render(e,t,n){let s=e.getContext(),r=e.state;r.buffers.color.setMask(!1),r.buffers.depth.setMask(!1),r.buffers.color.setLocked(!0),r.buffers.depth.setLocked(!0);let o,a;this.inverse?(o=0,a=1):(o=1,a=0),r.buffers.stencil.setTest(!0),r.buffers.stencil.setOp(s.REPLACE,s.REPLACE,s.REPLACE),r.buffers.stencil.setFunc(s.ALWAYS,o,4294967295),r.buffers.stencil.setClear(a),r.buffers.stencil.setLocked(!0),e.setRenderTarget(n),this.clear&&e.clear(),e.render(this.scene,this.camera),e.setRenderTarget(t),this.clear&&e.clear(),e.render(this.scene,this.camera),r.buffers.color.setLocked(!1),r.buffers.depth.setLocked(!1),r.buffers.color.setMask(!0),r.buffers.depth.setMask(!0),r.buffers.stencil.setLocked(!1),r.buffers.stencil.setFunc(s.EQUAL,1,4294967295),r.buffers.stencil.setOp(s.KEEP,s.KEEP,s.KEEP),r.buffers.stencil.setLocked(!0)}},hl=class extends Pi{constructor(){super(),this.needsSwap=!1}render(e){e.state.buffers.stencil.setLocked(!1),e.state.buffers.stencil.setTest(!1)}};var nr=class{constructor(e,t){if(this.renderer=e,this._pixelRatio=e.getPixelRatio(),t===void 0){let n=e.getSize(new oe);this._width=n.width,this._height=n.height,t=new wt(this._width*this._pixelRatio,this._height*this._pixelRatio,{type:Ut}),t.texture.name="EffectComposer.rt1"}else this._width=t.width,this._height=t.height;this.renderTarget1=t,this.renderTarget2=t.clone(),this.renderTarget2.texture.name="EffectComposer.rt2",this.writeBuffer=this.renderTarget1,this.readBuffer=this.renderTarget2,this.renderToScreen=!0,this.passes=[],this.copyPass=new Wn(ir),this.copyPass.material.blending=mn,this.timer=new Nr}swapBuffers(){let e=this.readBuffer;this.readBuffer=this.writeBuffer,this.writeBuffer=e}addPass(e){this.passes.push(e),e.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}insertPass(e,t){this.passes.splice(t,0,e),e.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}removePass(e){let t=this.passes.indexOf(e);t!==-1&&this.passes.splice(t,1)}isLastEnabledPass(e){for(let t=e+1;t<this.passes.length;t++)if(this.passes[t].enabled)return!1;return!0}render(e){this.timer.update(),e===void 0&&(e=this.timer.getDelta());let t=this.renderer.getRenderTarget(),n=!1;for(let s=0,r=this.passes.length;s<r;s++){let o=this.passes[s];if(o.enabled!==!1){if(o.renderToScreen=this.renderToScreen&&this.isLastEnabledPass(s),o.render(this.renderer,this.writeBuffer,this.readBuffer,e,n),o.needsSwap){if(n){let a=this.renderer.getContext(),l=this.renderer.state.buffers.stencil;l.setFunc(a.NOTEQUAL,1,4294967295),this.copyPass.render(this.renderer,this.writeBuffer,this.readBuffer,e),l.setFunc(a.EQUAL,1,4294967295)}this.swapBuffers()}io!==void 0&&(o instanceof io?n=!0:o instanceof hl&&(n=!1))}}this.renderer.setRenderTarget(t)}reset(e){if(e===void 0){let t=this.renderer.getSize(new oe);this._pixelRatio=this.renderer.getPixelRatio(),this._width=t.width,this._height=t.height,e=this.renderTarget1.clone(),e.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}this.renderTarget1.dispose(),this.renderTarget2.dispose(),this.renderTarget1=e,this.renderTarget2=e.clone(),this.writeBuffer=this.renderTarget1,this.readBuffer=this.renderTarget2}setSize(e,t){this._width=e,this._height=t;let n=this._width*this._pixelRatio,s=this._height*this._pixelRatio;this.renderTarget1.setSize(n,s),this.renderTarget2.setSize(n,s);for(let r=0;r<this.passes.length;r++)this.passes[r].setSize(n,s)}setPixelRatio(e){this._pixelRatio=e,this.setSize(this._width,this._height)}dispose(){this.renderTarget1.dispose(),this.renderTarget2.dispose(),this.copyPass.dispose()}};var sr=class extends Pi{constructor(e,t,n=null,s=null,r=null){super(),this.scene=e,this.camera=t,this.overrideMaterial=n,this.clearColor=s,this.clearAlpha=r,this.clear=!0,this.clearDepth=!1,this.needsSwap=!1,this.isRenderPass=!0,this._oldClearColor=new L}render(e,t,n){let s=e.autoClear;e.autoClear=!1;let r,o;this.overrideMaterial!==null&&(o=this.scene.overrideMaterial,this.scene.overrideMaterial=this.overrideMaterial),this.clearColor!==null&&(e.getClearColor(this._oldClearColor),e.setClearColor(this.clearColor,e.getClearAlpha())),this.clearAlpha!==null&&(r=e.getClearAlpha(),e.setClearAlpha(this.clearAlpha)),this.clearDepth==!0&&e.clearDepth(),e.setRenderTarget(this.renderToScreen?null:n),this.clear===!0&&e.clear(e.autoClearColor,e.autoClearDepth,e.autoClearStencil),e.render(this.scene,this.camera),this.clearColor!==null&&e.setClearColor(this._oldClearColor),this.clearAlpha!==null&&e.setClearAlpha(r),this.overrideMaterial!==null&&(this.scene.overrideMaterial=o),e.autoClear=s}};var Gp={name:"LuminosityHighPassShader",uniforms:{tDiffuse:{value:null},luminosityThreshold:{value:1},smoothWidth:{value:1},defaultColor:{value:new L(0)},defaultOpacity:{value:0}},vertexShader:`

		varying vec2 vUv;

		void main() {

			vUv = uv;

			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		uniform sampler2D tDiffuse;
		uniform vec3 defaultColor;
		uniform float defaultOpacity;
		uniform float luminosityThreshold;
		uniform float smoothWidth;

		varying vec2 vUv;

		void main() {

			vec4 texel = texture2D( tDiffuse, vUv );

			float v = luminance( texel.xyz );

			vec4 outputColor = vec4( defaultColor.rgb, defaultOpacity );

			float alpha = smoothstep( luminosityThreshold, luminosityThreshold + smoothWidth, v );

			gl_FragColor = mix( outputColor, texel, alpha );

		}`};var Xn=class i extends Pi{constructor(e,t=1,n,s){super(),this.strength=t,this.radius=n,this.threshold=s,this.resolution=e!==void 0?new oe(e.x,e.y):new oe(256,256),this.clearColor=new L(0,0,0),this.needsSwap=!1,this.renderTargetsHorizontal=[],this.renderTargetsVertical=[],this.nMips=5;let r=Math.round(this.resolution.x/2),o=Math.round(this.resolution.y/2);this.renderTargetBright=new wt(r,o,{type:Ut,depthBuffer:!1}),this.renderTargetBright.texture.name="UnrealBloomPass.bright",this.renderTargetBright.texture.generateMipmaps=!1;for(let h=0;h<this.nMips;h++){let d=new wt(r,o,{type:Ut,depthBuffer:!1});d.texture.name="UnrealBloomPass.h"+h,d.texture.generateMipmaps=!1,this.renderTargetsHorizontal.push(d);let u=new wt(r,o,{type:Ut,depthBuffer:!1});u.texture.name="UnrealBloomPass.v"+h,u.texture.generateMipmaps=!1,this.renderTargetsVertical.push(u),r=Math.round(r/2),o=Math.round(o/2)}let a=Gp;this.highPassUniforms=xn.clone(a.uniforms),this.highPassUniforms.luminosityThreshold.value=s,this.highPassUniforms.smoothWidth.value=.01,this.materialHighPassFilter=new ve({uniforms:this.highPassUniforms,vertexShader:a.vertexShader,fragmentShader:a.fragmentShader}),this.separableBlurMaterials=[];let l=[6,10,14,18,22];r=Math.round(this.resolution.x/2),o=Math.round(this.resolution.y/2);for(let h=0;h<this.nMips;h++)this.separableBlurMaterials.push(this._getSeparableBlurMaterial(l[h])),this.separableBlurMaterials[h].uniforms.invSize.value=new oe(1/r,1/o),r=Math.round(r/2),o=Math.round(o/2);this.compositeMaterial=this._getCompositeMaterial(this.nMips),this.compositeMaterial.uniforms.blurTexture1.value=this.renderTargetsVertical[0].texture,this.compositeMaterial.uniforms.blurTexture2.value=this.renderTargetsVertical[1].texture,this.compositeMaterial.uniforms.blurTexture3.value=this.renderTargetsVertical[2].texture,this.compositeMaterial.uniforms.blurTexture4.value=this.renderTargetsVertical[3].texture,this.compositeMaterial.uniforms.blurTexture5.value=this.renderTargetsVertical[4].texture,this.compositeMaterial.uniforms.bloomStrength.value=t,this.compositeMaterial.uniforms.bloomRadius.value=.1;let c=[1,.8,.6,.4,.2];this.compositeMaterial.uniforms.bloomFactors.value=c,this.bloomTintColors=[new P(1,1,1),new P(1,1,1),new P(1,1,1),new P(1,1,1),new P(1,1,1)],this.compositeMaterial.uniforms.bloomTintColors.value=this.bloomTintColors,this.copyUniforms=xn.clone(ir.uniforms),this.blendMaterial=new ve({uniforms:this.copyUniforms,vertexShader:ir.vertexShader,fragmentShader:ir.fragmentShader,premultipliedAlpha:!0,blending:Lt,depthTest:!1,depthWrite:!1,transparent:!0}),this._oldClearColor=new L,this._oldClearAlpha=1,this._basic=new In,this._fsQuad=new Gn(null)}dispose(){for(let e=0;e<this.renderTargetsHorizontal.length;e++)this.renderTargetsHorizontal[e].dispose();for(let e=0;e<this.renderTargetsVertical.length;e++)this.renderTargetsVertical[e].dispose();this.renderTargetBright.dispose();for(let e=0;e<this.separableBlurMaterials.length;e++)this.separableBlurMaterials[e].dispose();this.compositeMaterial.dispose(),this.blendMaterial.dispose(),this._basic.dispose(),this._fsQuad.dispose()}setSize(e,t){let n=Math.round(e/2),s=Math.round(t/2);this.renderTargetBright.setSize(n,s);for(let r=0;r<this.nMips;r++)this.renderTargetsHorizontal[r].setSize(n,s),this.renderTargetsVertical[r].setSize(n,s),this.separableBlurMaterials[r].uniforms.invSize.value=new oe(1/n,1/s),n=Math.round(n/2),s=Math.round(s/2)}render(e,t,n,s,r){e.getClearColor(this._oldClearColor),this._oldClearAlpha=e.getClearAlpha();let o=e.autoClear;e.autoClear=!1,e.setClearColor(this.clearColor,0),r&&e.state.buffers.stencil.setTest(!1),this.renderToScreen&&(this._fsQuad.material=this._basic,this._basic.map=n.texture,e.setRenderTarget(null),e.clear(),this._fsQuad.render(e)),this.highPassUniforms.tDiffuse.value=n.texture,this.highPassUniforms.luminosityThreshold.value=this.threshold,this._fsQuad.material=this.materialHighPassFilter,e.setRenderTarget(this.renderTargetBright),e.clear(),this._fsQuad.render(e);let a=this.renderTargetBright;for(let l=0;l<this.nMips;l++)this._fsQuad.material=this.separableBlurMaterials[l],this.separableBlurMaterials[l].uniforms.colorTexture.value=a.texture,this.separableBlurMaterials[l].uniforms.direction.value=i.BlurDirectionX,e.setRenderTarget(this.renderTargetsHorizontal[l]),e.clear(),this._fsQuad.render(e),this.separableBlurMaterials[l].uniforms.colorTexture.value=this.renderTargetsHorizontal[l].texture,this.separableBlurMaterials[l].uniforms.direction.value=i.BlurDirectionY,e.setRenderTarget(this.renderTargetsVertical[l]),e.clear(),this._fsQuad.render(e),a=this.renderTargetsVertical[l];this._fsQuad.material=this.compositeMaterial,this.compositeMaterial.uniforms.bloomStrength.value=this.strength,this.compositeMaterial.uniforms.bloomRadius.value=this.radius,this.compositeMaterial.uniforms.bloomTintColors.value=this.bloomTintColors,e.setRenderTarget(this.renderTargetsHorizontal[0]),e.clear(),this._fsQuad.render(e),this._fsQuad.material=this.blendMaterial,this.copyUniforms.tDiffuse.value=this.renderTargetsHorizontal[0].texture,r&&e.state.buffers.stencil.setTest(!0),this.renderToScreen?(e.setRenderTarget(null),this._fsQuad.render(e)):(e.setRenderTarget(n),this._fsQuad.render(e)),e.setClearColor(this._oldClearColor,this._oldClearAlpha),e.autoClear=o}_getSeparableBlurMaterial(e){let t=[],n=e/3;for(let o=0;o<e;o++)t.push(.39894*Math.exp(-.5*o*o/(n*n))/n);let s=[],r=[];for(let o=1;o<e;o+=2){let a=t[o],l=o+1<e?t[o+1]:0,c=a+l;s.push((o*a+(o+1)*l)/c),r.push(c)}return new ve({defines:{KERNEL_PAIRS:s.length},uniforms:{colorTexture:{value:null},invSize:{value:new oe(.5,.5)},direction:{value:new oe(.5,.5)},centerWeight:{value:t[0]},gaussianOffsets:{value:s},gaussianWeights:{value:r}},vertexShader:`

				varying vec2 vUv;

				void main() {

					vUv = uv;
					gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

				}`,fragmentShader:`

				#include <common>

				varying vec2 vUv;

				uniform sampler2D colorTexture;
				uniform vec2 invSize;
				uniform vec2 direction;
				uniform float centerWeight;
				uniform float gaussianOffsets[KERNEL_PAIRS];
				uniform float gaussianWeights[KERNEL_PAIRS];

				void main() {

					vec3 diffuseSum = texture2D( colorTexture, vUv ).rgb * centerWeight;

					for ( int i = 0; i < KERNEL_PAIRS; i ++ ) {

						vec2 uvOffset = direction * invSize * gaussianOffsets[ i ];
						vec3 sample1 = texture2D( colorTexture, vUv + uvOffset ).rgb;
						vec3 sample2 = texture2D( colorTexture, vUv - uvOffset ).rgb;
						diffuseSum += ( sample1 + sample2 ) * gaussianWeights[ i ];

					}

					gl_FragColor = vec4( diffuseSum, 1.0 );

				}`})}_getCompositeMaterial(e){return new ve({defines:{NUM_MIPS:e},uniforms:{blurTexture1:{value:null},blurTexture2:{value:null},blurTexture3:{value:null},blurTexture4:{value:null},blurTexture5:{value:null},bloomStrength:{value:1},bloomFactors:{value:null},bloomTintColors:{value:null},bloomRadius:{value:0}},vertexShader:`

				varying vec2 vUv;

				void main() {

					vUv = uv;
					gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

				}`,fragmentShader:`

				varying vec2 vUv;

				uniform sampler2D blurTexture1;
				uniform sampler2D blurTexture2;
				uniform sampler2D blurTexture3;
				uniform sampler2D blurTexture4;
				uniform sampler2D blurTexture5;
				uniform float bloomStrength;
				uniform float bloomRadius;
				uniform float bloomFactors[NUM_MIPS];
				uniform vec3 bloomTintColors[NUM_MIPS];

				float lerpBloomFactor( const in float factor ) {

					float mirrorFactor = 1.2 - factor;
					return mix( factor, mirrorFactor, bloomRadius );

				}

				void main() {

					// 3.0 for backwards compatibility with previous alpha-based intensity
					vec3 bloom = 3.0 * bloomStrength * (
						lerpBloomFactor( bloomFactors[ 0 ] ) * bloomTintColors[ 0 ] * texture2D( blurTexture1, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 1 ] ) * bloomTintColors[ 1 ] * texture2D( blurTexture2, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 2 ] ) * bloomTintColors[ 2 ] * texture2D( blurTexture3, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 3 ] ) * bloomTintColors[ 3 ] * texture2D( blurTexture4, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 4 ] ) * bloomTintColors[ 4 ] * texture2D( blurTexture5, vUv ).rgb
					);

					float bloomAlpha = max( bloom.r, max( bloom.g, bloom.b ) );
					gl_FragColor = vec4( bloom, bloomAlpha );

				}`})}};Xn.BlurDirectionX=new oe(1,0);Xn.BlurDirectionY=new oe(0,1);var Wp=[new L(8956671),new L(16755455),new L(11206655),new L(16768426),new L(16772812),new L(16777215),new L(16746632),new L(8978312),new L(16777096),new L(8978431)],Xp=class{scene;camera;renderer;blackHoleMesh;eventHorizonMesh;accretionDiskMesh;starPoints;group;diskUniforms;starUniforms;eventHorizonUniforms;lensingUniforms;composer;bloomPass;lensingPass;previousToneMapping=Ni;previousToneMappingExposure=1;config;clock=new Vi;blackHoleScreenPos=new P;disposed=!1;animationFrameId=null;audioEffects;audioBass=0;audioMid=0;audioHigh=0;orientation={x:0,y:0,z:0};constructor(i,e,t,n={}){this.scene=i,this.camera=e,this.renderer=t;let s=Np();if(this.config={colorScheme:{...s.colorScheme,...n.colorScheme},core:{...s.core,...n.core},disk:{...s.disk,...n.disk},colors:{...s.colors,...n.colors},stars:{...s.stars,...n.stars},animation:{...s.animation,...n.animation},effects:{...s.effects,...n.effects},audioEffects:{...s.audioEffects,...n.audioEffects},scale:n.scale??s.scale},n.colorScheme?.scheme){this.config.colors=dh(n.colorScheme.scheme);let r=fh(n.colorScheme.scheme);this.config.effects={...this.config.effects,...r}}this.audioEffects=this.config.audioEffects,this.group=new Vt,this.group.scale.setScalar(this.config.scale),this.scene.add(this.group),this.createBlackHole(),this.createEventHorizon(),this.createAccretionDisk(),this.createStarField(),this.composer=new nr(this.renderer),this.composer.addPass(new sr(this.scene,this.camera)),this.bloomPass=new Xn(new oe(this.renderer.domElement.width,this.renderer.domElement.height),this.config.effects.bloomIntensity,this.config.effects.bloomRadius,this.config.effects.bloomThreshold),this.composer.addPass(this.bloomPass),this.lensingPass=new Wn(Fp),this.lensingUniforms=this.lensingPass.uniforms,this.lensingUniforms.lensingStrength.value=this.config.effects.lensingStrength,this.lensingUniforms.lensingRadius.value=this.config.effects.lensingRadius,this.lensingUniforms.chromaticAberration.value=this.config.effects.chromaticAberration,this.lensingUniforms.aspectRatio.value=this.renderer.domElement.width/this.renderer.domElement.height,this.composer.addPass(this.lensingPass),this.previousToneMapping=this.renderer.toneMapping,this.previousToneMappingExposure=this.renderer.toneMappingExposure,this.renderer.toneMapping=gn,this.renderer.toneMappingExposure=1.2,this.startAnimation()}createBlackHole(){let i=this.config.core.blackHoleRadius??this.config.core.radius,e=new Ei(i,128,64),t=new In({color:0});this.blackHoleMesh=new Xe(e,t),this.blackHoleMesh.renderOrder=0,this.group.add(this.blackHoleMesh)}createEventHorizon(){let i=this.config.core.eventHorizonRadius??this.config.core.radius*1.05,e=new Ei(i,128,64);this.eventHorizonUniforms=Hp(this.config.core.glowIntensity,this.config.core.pulseSpeed,this.camera.position);let t=Vp(this.eventHorizonUniforms);this.eventHorizonMesh=new Xe(e,t),this.group.add(this.eventHorizonMesh)}createAccretionDisk(){let i=(this.config.core.blackHoleRadius??this.config.core.radius)+this.config.disk.innerRadius,e=this.config.disk.outerRadius,t=new qi(i,e,256,128);this.diskUniforms=kp(i,e,this.config.colors,this.config.disk.flowSpeed,this.config.disk.noiseScale,this.config.disk.density);let n=zp(this.diskUniforms);this.accretionDiskMesh=new Xe(t,n),this.accretionDiskMesh.rotation.x=this.config.disk.tiltAngle,this.accretionDiskMesh.renderOrder=1,this.group.add(this.accretionDiskMesh)}createStarField(){let i=new ut,e=this.config.stars.count,t=this.config.stars.fieldRadius,n=new Float32Array(e*3),s=new Float32Array(e*3),r=new Float32Array(e),o=new Float32Array(e);for(let l=0;l<e;l++){let c=l*3,h=Math.acos(-1+2*l/e),d=Math.sqrt(e*Math.PI)*h,u=Math.cbrt(Math.random())*t+100;n[c]=u*Math.sin(h)*Math.cos(d),n[c+1]=u*Math.sin(h)*Math.sin(d),n[c+2]=u*Math.cos(h);let f=Wp[Math.floor(Math.random()*Wp.length)].clone();f.multiplyScalar(Math.random()*.7+.3),s[c]=f.r,s[c+1]=f.g,s[c+2]=f.b,r[l]=Oe.randFloat(.6,3),o[l]=Math.random()*Math.PI*2}i.setAttribute("position",new He(n,3)),i.setAttribute("color",new He(s,3)),i.setAttribute("size",new He(r,1)),i.setAttribute("twinkle",new He(o,1)),this.starUniforms=Op(this.renderer.getPixelRatio(),this.config.stars.twinkleSpeed);let a=Bp(this.starUniforms);this.starPoints=new xi(i,a),this.scene.add(this.starPoints)}startAnimation(){let i=_i(),e=t=>{this.disposed||(this.animationFrameId=requestAnimationFrame(e),i(t)&&(this.update(),this.composer.render()))};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}update(i){if(this.disposed)return;let e=Math.min(i??this.clock.getDelta(),.05),t=this.clock.getElapsedTime();this.updateAudio(),this.diskUniforms.uTime.value=t,this.starUniforms.uTime.value=t,this.eventHorizonUniforms.uTime.value=t,this.eventHorizonUniforms.uCameraPosition.value.copy(this.camera.position),this.audioEffects.enabled&&(this.diskUniforms.uAudioBass.value=this.audioBass*this.audioEffects.bassDiskGlow,this.diskUniforms.uAudioMid.value=this.audioMid*this.audioEffects.midDiskSpeed,this.starUniforms.uAudioHigh.value=this.audioHigh*this.audioEffects.highStarTwinkle,this.eventHorizonUniforms.uAudioBass.value=this.audioBass*this.audioEffects.bassDiskGlow),this.accretionDiskMesh.rotation.z+=e*this.config.animation.diskRotationSpeed,this.starPoints.rotation.y+=e*this.config.animation.starsRotationSpeed,this.starPoints.rotation.x+=e*this.config.animation.starsRotationSpeed*.3,this.blackHoleScreenPos.copy(this.blackHoleMesh.position),this.blackHoleScreenPos.applyMatrix4(this.group.matrixWorld),this.blackHoleScreenPos.project(this.camera),this.lensingUniforms.blackHoleScreenPos.value.set((this.blackHoleScreenPos.x+1)/2,(this.blackHoleScreenPos.y+1)/2)}updateAudio(){}setState(i){let e=this.config.audioEffects.reactivity;switch(i){case"listening":this.config.animation.diskRotationSpeed=.008,this.audioEffects.reactivity=e*1.5;break;case"thinking":this.config.animation.diskRotationSpeed=.015,this.diskUniforms.uFlowSpeed.value=this.config.disk.flowSpeed*1.5;break;case"speaking":this.config.animation.diskRotationSpeed=.01,this.audioEffects.reactivity=e*2;break;default:this.config.animation.diskRotationSpeed=.005,this.diskUniforms.uFlowSpeed.value=this.config.disk.flowSpeed,this.audioEffects.reactivity=e}}setAudioLevels(i,e,t){let n=this.audioEffects.smoothing;this.audioBass=Oe.lerp(this.audioBass,i,1-n),this.audioMid=Oe.lerp(this.audioMid,e,1-n),this.audioHigh=Oe.lerp(this.audioHigh,t,1-n)}setColorScheme(i){this.config.colorScheme.scheme=i,this.config.colors=dh(i);let e=fh(i);Object.assign(this.config.effects,e),ph(this.diskUniforms,this.config.colors),this.updateEffects()}setColors(i){Object.assign(this.config.colors,i),ph(this.diskUniforms,this.config.colors)}setCoreRadius(i){this.config.core.radius=i,this.setBlackHoleRadius(i),this.setEventHorizonRadius(i*1.05)}setBlackHoleRadius(i){this.config.core.blackHoleRadius=i,this.blackHoleMesh.geometry.dispose(),this.blackHoleMesh.geometry=new Ei(i,128,64);let e=i*1.05;this.config.core.eventHorizonRadius=e,this.eventHorizonMesh.geometry.dispose(),this.eventHorizonMesh.geometry=new Ei(e,128,64);let t=i+this.config.disk.innerRadius,n=this.config.disk.outerRadius;this.diskUniforms.uInnerRadius.value=t,this.accretionDiskMesh.geometry.dispose(),this.accretionDiskMesh.geometry=new qi(t,n,256,128)}setEventHorizonRadius(i){this.config.core.eventHorizonRadius=i,this.eventHorizonMesh.geometry.dispose(),this.eventHorizonMesh.geometry=new Ei(i,128,64)}setDiskOuterRadius(i){this.config.disk.outerRadius=i;let e=this.config.core.radius+this.config.disk.innerRadius;this.diskUniforms.uOuterRadius.value=i,this.accretionDiskMesh.geometry.dispose(),this.accretionDiskMesh.geometry=new qi(e,i,256,128)}setDiskInnerRadius(i){this.config.disk.innerRadius=i;let e=this.config.core.radius+i,t=this.config.disk.outerRadius;this.diskUniforms.uInnerRadius.value=e,this.accretionDiskMesh.geometry.dispose(),this.accretionDiskMesh.geometry=new qi(e,t,256,128)}setGlowIntensity(i){this.config.core.glowIntensity=i,this.eventHorizonUniforms.uGlowIntensity.value=i}setPulseSpeed(i){this.config.core.pulseSpeed=i,this.eventHorizonUniforms.uPulseSpeed.value=i}setDiskFlowSpeed(i){this.config.disk.flowSpeed=i,this.diskUniforms.uFlowSpeed.value=i}setDiskNoiseScale(i){this.config.disk.noiseScale=i,this.diskUniforms.uNoiseScale.value=i}setDiskDensity(i){this.config.disk.density=i,this.diskUniforms.uDensity.value=i}setDiskTiltAngle(i){this.config.disk.tiltAngle=i,this.accretionDiskMesh.rotation.x=i}setTwinkleSpeed(i){this.config.stars.twinkleSpeed=i,this.starUniforms.uTwinkleSpeed.value=i}setAutoRotate(i){this.config.animation.autoRotate=i}setDiskRotationSpeed(i){this.config.animation.diskRotationSpeed=i}setStarsRotationSpeed(i){this.config.animation.starsRotationSpeed=i}setBloomIntensity(i){this.config.effects.bloomIntensity=i,this.bloomPass.strength=i}setBloomThreshold(i){this.config.effects.bloomThreshold=i,this.bloomPass.threshold=i}setBloomRadius(i){this.config.effects.bloomRadius=i,this.bloomPass.radius=i}setLensingStrength(i){this.config.effects.lensingStrength=i,this.lensingUniforms.lensingStrength.value=i}setLensingRadius(i){this.config.effects.lensingRadius=i,this.lensingUniforms.lensingRadius.value=i}setChromaticAberration(i){this.config.effects.chromaticAberration=i,this.lensingUniforms.chromaticAberration.value=i}setScale(i){this.config.scale=i,this.group.scale.setScalar(i)}setCameraZoom(i){this.camera.zoom=i,this.camera.updateProjectionMatrix()}getCameraZoom(){return this.camera.zoom}setAudioEnabled(i){this.audioEffects.enabled=i,i||(this.diskUniforms.uAudioBass.value=0,this.diskUniforms.uAudioMid.value=0,this.starUniforms.uAudioHigh.value=0,this.eventHorizonUniforms.uAudioBass.value=0)}setAudioReactivity(i){this.audioEffects.reactivity=i}updateEffects(){this.bloomPass.strength=this.config.effects.bloomIntensity,this.bloomPass.threshold=this.config.effects.bloomThreshold,this.bloomPass.radius=this.config.effects.bloomRadius,this.lensingUniforms.lensingStrength.value=this.config.effects.lensingStrength,this.lensingUniforms.lensingRadius.value=this.config.effects.lensingRadius,this.lensingUniforms.chromaticAberration.value=this.config.effects.chromaticAberration}getColorScheme(){return{...this.config.colorScheme}}getColors(){return{...this.config.colors}}getScale(){return this.config.scale}getConfig(){return JSON.parse(JSON.stringify(this.config))}getGroup(){return this.group}getMesh(){return this.blackHoleMesh}setOrientation(i,e,t){this.orientation={x:i,y:e,z:t},this.group.rotation.x=i,this.group.rotation.y=e,this.group.rotation.z=t}getOrientation(){return{...this.orientation}}onResize(i,e){this.composer.setSize(i,e),this.bloomPass.resolution.set(i,e),this.lensingUniforms.aspectRatio.value=i/e,this.starUniforms.uPixelRatio.value=this.renderer.getPixelRatio()}dispose(){this.disposed||(this.disposed=!0,this.stopAnimation(),this.renderer.toneMapping=this.previousToneMapping,this.renderer.toneMappingExposure=this.previousToneMappingExposure,this.composer.dispose(),this.bloomPass.dispose(),this.lensingPass.dispose(),this.blackHoleMesh.geometry.dispose(),this.eventHorizonMesh.geometry.dispose(),this.accretionDiskMesh.geometry.dispose(),this.starPoints.geometry.dispose(),this.blackHoleMesh.material.dispose(),this.eventHorizonMesh.material.dispose(),this.accretionDiskMesh.material.dispose(),this.starPoints.material.dispose(),this.group.remove(this.blackHoleMesh),this.group.remove(this.eventHorizonMesh),this.group.remove(this.accretionDiskMesh),this.scene.remove(this.starPoints),this.scene.remove(this.group))}};var qp={particleCount:12e3,particleSize:.1,faceScale:2.8,color:"#aaccff",secondaryColor:"#7744dd",opacity:.9,mouthAmplitude:.7,breathingSpeed:1,breathingAmplitude:.006,driftSpeed:.18,driftAmplitude:.002,speakingReactivity:1.6,listeningPulse:.35,thinkingSpeed:1.8,ambientParticles:40,ambientRadius:4.2,depthSpread:1.1},Yp={reactivity:1.6,smoothing:.8,mouthScale:2.4,eyeScale:.3,ambientScale:.35};function Kp(i,e,t,n,s){let r=[],o=new Map,a=["forehead","leftEyebrow","rightEyebrow","leftEye","rightEye","nose","cheeks","mouth","mouthInner","chin","faceSurface","ambient"];for(let g of a)o.set(g,{indices:[],basePositions:[]});let l=0,c=(g,x,m,p)=>{let y=x*e,E=m*e,_=p*e;r.push(y,E,_);let T=o.get(g);T.indices.push(l),T.basePositions.push(y,E,_),l++},h=Math.max(2500,i),d=Math.max(80,Math.round(Math.sqrt(h*.75))),u=Math.max(110,Math.round(Math.sqrt(h*1.35)));for(let g=0;g<u;g++)for(let x=0;x<d;x++){let m=x/(d-1)*2-1,p=1.1-g/(u-1)*2.3,y=jp(p);if(y<=.01||Math.abs(m)>y)continue;let E=MS(m,p)*t;c(SS(m,p),m,p,E)}for(let g=0;g<n;g++){let x=Math.acos(2*Math.random()-1),m=Math.random()*Math.PI*2,p=(.6+Math.random()*.8)*s;c("ambient",p*Math.sin(x)*Math.cos(m)/e,p*Math.sin(x)*Math.sin(m)/e,p*Math.cos(x)*.2/e)}let f=[];for(let g of a){let x=o.get(g);x.indices.length!==0&&f.push({name:g,indices:x.indices,basePositions:new Float32Array(x.basePositions)})}return{positions:new Float32Array(r),regions:f,totalCount:l}}function jp(i){if(i>1){let t=(i-1)/.1;return Math.max(0,.45*(1-t))}if(i>.4)return .62-(i-.4)/.6*.17;if(i>-.1)return .62+(.1-Math.abs(i-.1))*.06;if(i>-.6)return .64*(1-(-i-.1)/.5*.35);if(i>-1)return .42*(1-(-i-.6)/.4*.55);let e=(-i-1)/.2;return Math.max(0,.19*(1-e))}function MS(i,e){let t=jp(e);if(t<.01)return 0;let n=i/t,s=Math.sqrt(Math.max(0,1-n*n*.85))*.55,r=(e+.1)/1.2;s*=.6+.4*Math.sqrt(Math.max(0,1-r*r*.4)),s+=mi(i,e,0,.38,.35,.05)*.08,s+=mi(i,e,-.3,.35,.12,.04)*.06,s+=mi(i,e,.3,.35,.12,.04)*.06,s-=mi(i,e,-.28,.18,.12,.07)*.2,s-=mi(i,e,.28,.18,.12,.07)*.2;let o=Zp(e,.25,0)*Zp(e,-.35,-.15);return s+=Math.exp(-i*i/.006)*o*.25,s+=mi(i,e,0,-.28,.06,.05)*.28,s+=mi(i,e,-.08,-.3,.04,.03)*.06,s+=mi(i,e,.08,-.3,.04,.03)*.06,s+=mi(i,e,-.42,0,.15,.12)*.08,s+=mi(i,e,.42,0,.15,.12)*.08,s-=Math.exp(-i*i/.002)*bS(e,-.35,.06)*.06,s+=mi(i,e,0,-.42,.18,.03)*.07,s+=mi(i,e,0,-.48,.16,.03)*.05,s+=mi(i,e,0,-.8,.12,.1)*.1,s-=mi(i,e,-.5,.3,.1,.1)*.04,s-=mi(i,e,.5,.3,.1,.1)*.04,s}function SS(i,e){let t=Math.abs(i);return ul(i,e,-.28,.18,.13,.08)?"leftEye":ul(i,e,.28,.18,.13,.08)?"rightEye":ul(i,e,-.28,.34,.16,.035)?"leftEyebrow":ul(i,e,.28,.34,.16,.035)?"rightEyebrow":t<.1&&e<.2&&e>-.35?"nose":t<.16&&e>-.48&&e<-.41?"mouthInner":t<.22&&e>-.54&&e<-.36?"mouth":e<-.65&&t<.25?"chin":t>.28&&e>-.5&&e<.15?"cheeks":e>.4?"forehead":"faceSurface"}function mi(i,e,t,n,s,r){let o=(i-t)/s,a=(e-n)/r,l=o*o+a*a;return l<1?(1-l)*(1-l):0}function bS(i,e,t){let n=(i-e)/t,s=n*n;return s<1?(1-s)*(1-s):0}function Zp(i,e,t){let n=Math.max(0,Math.min(1,(i-e)/(t-e)));return n*n*(3-2*n)}function ul(i,e,t,n,s,r){let o=(i-t)/s,a=(e-n)/r;return o*o+a*a<1}function no(i,e){return i.find(t=>t.name===e)}var wS=`
  attribute float size;
  attribute float alpha;
  attribute vec3 customColor;
  varying float vAlpha;
  varying vec3 vColor;

  void main() {
    vAlpha = alpha;
    vColor = customColor;
    vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
    gl_PointSize = size * (80.0 / -mvPosition.z);
    gl_Position = projectionMatrix * mvPosition;
  }
`,TS=`
  varying float vAlpha;
  varying vec3 vColor;

  void main() {
    vec2 center = gl_PointCoord - vec2(0.5);
    float dist = length(center);
    if (dist > 0.5) discard;

    float softEdge = 1.0 - smoothstep(0.15, 0.5, dist);
    float glow = exp(-dist * dist * 10.0);
    float finalAlpha = vAlpha * mix(softEdge, glow, 0.5);

    gl_FragColor = vec4(vColor, finalAlpha);
  }
`,$p=class{scene;camera;renderer;audio;points;geometry;material;group;config;regions=[];totalCount=0;positionsAttr;sizesAttr;alphasAttr;colorsAttr;basePositions;baseSizes;baseAlphas;currentState="idle";clock=new Vi;disposed=!1;animationFrameId=null;audioEffects;smoothedAudio=0;smoothedBass=0;smoothedMid=0;smoothedHigh=0;listeningBlend=0;thinkingBlend=0;speakingBlend=0;targetListening=0;targetThinking=0;targetSpeaking=0;mouthOpenAmount=0;targetMouthOpen=0;constructor(i){this.scene=i.scene,this.camera=i.camera,this.renderer=i.renderer,this.audio=i.audio,this.config={...qp,...i},this.audioEffects={...Yp},this.group=new Vt,this.buildGeometry(),this.createMaterial(),this.createPoints(),this.scene.add(this.group),this.startAnimation()}buildGeometry(){let{positions:i,regions:e,totalCount:t}=Kp(this.config.particleCount,this.config.faceScale,this.config.depthSpread,this.config.ambientParticles,this.config.ambientRadius);this.regions=e,this.totalCount=t,this.geometry=new ut,this.basePositions=new Float32Array(i);let n=new Float32Array(i),s=new Float32Array(t),r=new Float32Array(t),o=new Float32Array(t*3),a=new L(this.config.color),l=new L(this.config.secondaryColor),c=new Set(no(e,"ambient")?.indices??[]),h=1/0,d=-1/0;for(let f=0;f<t;f++){if(c.has(f))continue;let g=n[f*3+2];g<h&&(h=g),g>d&&(d=g)}let u=d-h||1;for(let f=0;f<t;f++){let g=c.has(f);s[f]=g?this.config.particleSize*(.15+Math.random()*.25):this.config.particleSize*(.7+Math.random()*.5),r[f]=g?this.config.opacity*(.04+Math.random()*.1):this.config.opacity*(.55+Math.random()*.45);let x=n[f*3+2],m=g?.5+Math.random()*.5:1-Math.max(0,Math.min(1,(x-h)/u)),p=a.clone().lerp(l,m*.8);o[f*3]=p.r,o[f*3+1]=p.g,o[f*3+2]=p.b}this.baseSizes=new Float32Array(s),this.baseAlphas=new Float32Array(r),this.positionsAttr=new He(n,3),this.sizesAttr=new He(s,1),this.alphasAttr=new He(r,1),this.colorsAttr=new He(o,3),this.geometry.setAttribute("position",this.positionsAttr),this.geometry.setAttribute("size",this.sizesAttr),this.geometry.setAttribute("alpha",this.alphasAttr),this.geometry.setAttribute("customColor",this.colorsAttr)}createMaterial(){this.material=new ve({vertexShader:wS,fragmentShader:TS,transparent:!0,depthWrite:!1,blending:Lt})}createPoints(){this.points=new xi(this.geometry,this.material),this.group.add(this.points)}startAnimation(){let i=_i(),e=t=>{this.disposed||(this.animationFrameId=requestAnimationFrame(e),i(t)&&this.update())};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}update(){if(this.disposed)return;let i=this.clock.getElapsedTime(),e=Math.min(this.clock.getDelta(),.05);this.updateAudioAnalysis(),this.updateBlends(e),this.updateMouth(e,i),this.animateParticles(i),this.positionsAttr.needsUpdate=!0,this.sizesAttr.needsUpdate=!0,this.alphasAttr.needsUpdate=!0,this.renderer.render(this.scene,this.camera)}updateAudioAnalysis(){if(!this.audio.getAnalyser())return;let i=this.audio.getFrequencyData();if(!i||i.length===0)return;let e=i.length,t=Math.floor(e*.1),n=Math.floor(e*.4),s=0,r=0,o=0;for(let l=0;l<t;l++)s+=i[l];for(let l=t;l<n;l++)r+=i[l];for(let l=n;l<e;l++)o+=i[l];s=s/t/255,r=r/(n-t)/255,o=o/(e-n)/255;let a=this.audioEffects.smoothing;this.smoothedBass=this.smoothedBass*a+s*(1-a),this.smoothedMid=this.smoothedMid*a+r*(1-a),this.smoothedHigh=this.smoothedHigh*a+o*(1-a),this.smoothedAudio=this.smoothedBass*.5+this.smoothedMid*.35+this.smoothedHigh*.15}updateBlends(i){this.listeningBlend+=(this.targetListening-this.listeningBlend)*5*i,this.thinkingBlend+=(this.targetThinking-this.thinkingBlend)*5*i,this.speakingBlend+=(this.targetSpeaking-this.speakingBlend)*5*i}updateMouth(i,e){if(this.currentState==="speaking"){let t=.06+(Math.sin(e*16)*.5+.5)*.08+(Math.sin(e*23+1.3)*.5+.5)*.04,n=this.smoothedAudio*this.audioEffects.reactivity,s=Math.max(n,t);this.targetMouthOpen=s*this.config.mouthAmplitude*this.audioEffects.mouthScale}else this.targetMouthOpen=0;this.mouthOpenAmount+=(this.targetMouthOpen-this.mouthOpenAmount)*10*i}animateParticles(i){let e=this.positionsAttr.array,t=this.sizesAttr.array,n=this.alphasAttr.array,s=this.basePositions,r=this.config.faceScale;t.set(this.baseSizes),n.set(this.baseAlphas);let o=Math.sin(i*this.config.breathingSpeed)*this.config.breathingAmplitude,a=i*this.config.driftSpeed;for(let l of this.regions){let c=l.name,h=c==="ambient",d=c==="mouth"||c==="mouthInner",u=c==="chin",f=c==="leftEye"||c==="rightEye",g=c==="leftEyebrow"||c==="rightEyebrow",x=c==="cheeks";for(let m=0;m<l.indices.length;m++){let p=l.indices[m],y=p*3,E=s[y],_=s[y+1],T=s[y+2],w=0,v=0,S=0;w+=E*o,v+=_*o,S+=T*o*.5;let I=p*1.618;if(w+=Math.sin(a+I)*this.config.driftAmplitude*r,v+=Math.cos(a*.7+I*.5)*this.config.driftAmplitude*r,S+=Math.sin(a*.5+I*1.3)*this.config.driftAmplitude*r*.3,d&&this.speakingBlend>.01){let R=_<-.45*r?-1:1,U=this.mouthOpenAmount*r;v+=R*U*(c==="mouthInner"?1.5:.8);let F=this.smoothedHigh*.02*r*this.speakingBlend*this.audioEffects.reactivity;w+=Math.sin(i*18+p)*F,v+=Math.cos(i*22+p*.7)*F}if(u&&this.speakingBlend>.01&&(v-=this.mouthOpenAmount*.4*r),x&&this.speakingBlend>.01&&(w+=Math.sign(E)*this.smoothedBass*.025*r*this.speakingBlend*this.audioEffects.reactivity),f&&this.speakingBlend>.01&&(v-=this.smoothedAudio*.008*r*this.speakingBlend*this.audioEffects.reactivity),g&&this.listeningBlend>.01&&(v+=this.listeningBlend*.03*r,v+=this.smoothedMid*.015*r*this.listeningBlend),this.listeningBlend>.01&&!h){let R=Math.sin(i*3+p*.08)*this.config.listeningPulse*this.listeningBlend;S+=R*.01*r}if(this.thinkingBlend>.01&&!h){let R=Math.sin(i*this.config.thinkingSpeed+(E+_)/r*3);S+=R*.012*r*this.thinkingBlend}if(h){let R=this.smoothedAudio*this.audioEffects.ambientScale*this.speakingBlend*this.audioEffects.reactivity,U=R*.4*r;w+=Math.sin(i*1.5+p*.3)*U,v+=Math.cos(i*1.2+p*.7)*U,n[p]=Math.min(1,.05+R*.4)}e[y]=E+w,e[y+1]=_+v,e[y+2]=T+S,d&&this.speakingBlend>.01&&(t[p]=this.config.particleSize*(.7+p%4*.08)*(1+this.smoothedAudio*.6*this.speakingBlend))}}}setState(i){this.currentState=i,this.targetListening=i==="listening"?1:0,this.targetThinking=i==="thinking"?1:0,this.targetSpeaking=i==="speaking"?1:0}setColor(i){this.config.color=i,this.rebuildColors()}setSecondaryColor(i){this.config.secondaryColor=i,this.rebuildColors()}setParticleSize(i){this.config.particleSize=Math.max(.02,i);let e=this.sizesAttr.array,t=new Set(no(this.regions,"ambient")?.indices??[]);for(let n=0;n<this.totalCount;n++)e[n]=t.has(n)?this.config.particleSize*(.15+Math.random()*.25):this.config.particleSize*(.7+Math.random()*.5);this.baseSizes=new Float32Array(e),this.sizesAttr.needsUpdate=!0}setOpacity(i){this.config.opacity=i;let e=this.alphasAttr.array,t=new Set(no(this.regions,"ambient")?.indices??[]);for(let n=0;n<this.totalCount;n++)e[n]=t.has(n)?i*(.04+Math.random()*.1):i*(.55+Math.random()*.45);this.baseAlphas=new Float32Array(e),this.alphasAttr.needsUpdate=!0}setFaceScale(i){this.config.faceScale=i,this.rebuild()}setDepthSpread(i){this.config.depthSpread=i,this.rebuild()}setMouthAmplitude(i){this.config.mouthAmplitude=i}setBreathingSpeed(i){this.config.breathingSpeed=i}setBreathingAmplitude(i){this.config.breathingAmplitude=i}setDriftSpeed(i){this.config.driftSpeed=i}setDriftAmplitude(i){this.config.driftAmplitude=i}setListeningPulse(i){this.config.listeningPulse=i}setThinkingSpeed(i){this.config.thinkingSpeed=i}setSpeakingReactivity(i){this.config.speakingReactivity=i,this.audioEffects.reactivity=i}setScale(i){this.group.scale.setScalar(i)}getScale(){return this.group.scale.x}setAudioLevels(i,e,t){let n=this.audioEffects.smoothing;this.smoothedBass=this.smoothedBass*n+i*(1-n),this.smoothedMid=this.smoothedMid*n+e*(1-n),this.smoothedHigh=this.smoothedHigh*n+t*(1-n),this.smoothedAudio=this.smoothedBass*.5+this.smoothedMid*.35+this.smoothedHigh*.15}setAmbientParticles(i){this.config.ambientParticles=i,this.rebuild()}setAmbientRadius(i){this.config.ambientRadius=i,this.rebuild()}getConfig(){return{...this.config}}getGroup(){return this.group}getMesh(){return this.points}rebuildColors(){let i=this.colorsAttr.array,e=new L(this.config.color),t=new L(this.config.secondaryColor),n=new Set(no(this.regions,"ambient")?.indices??[]),s=this.positionsAttr.array,r=1/0,o=-1/0;for(let l=0;l<this.totalCount;l++){if(n.has(l))continue;let c=s[l*3+2];c<r&&(r=c),c>o&&(o=c)}let a=o-r||1;for(let l=0;l<this.totalCount;l++){let c=n.has(l),h=s[l*3+2],d=c?.5+Math.random()*.5:(1-Math.max(0,Math.min(1,(h-r)/a)))*.8,u=e.clone().lerp(t,d);i[l*3]=u.r,i[l*3+1]=u.g,i[l*3+2]=u.b}this.colorsAttr.needsUpdate=!0}rebuild(){this.group.remove(this.points),this.geometry.dispose(),this.buildGeometry(),this.createPoints()}dispose(){this.disposed||(this.disposed=!0,this.stopAnimation(),this.geometry.dispose(),this.material.dispose(),this.group.remove(this.points),this.scene.remove(this.group))}};var Jp={"light-brown":{base:"#8f4b24",secondary:"#b06a34",accent:"#e2a24d",limbal:"#3b1d10",collarette:"#a35a2c",crypt:"#2a160d",streak:"#f0b265"},hazel:{base:"#6b4b23",secondary:"#a37229",accent:"#d0a73c",limbal:"#2b190a",collarette:"#845223",crypt:"#1d1208",streak:"#d6b45b"},"blue-grey":{base:"#5f7692",secondary:"#9bb6cc",accent:"#dceaf7",limbal:"#1a2533",collarette:"#9a8673",crypt:"#132338",streak:"#e8f3ff"},"green-blue":{base:"#2f8f84",secondary:"#4ac1aa",accent:"#a1e75c",limbal:"#12483e",collarette:"#3ea892",crypt:"#0d3129",streak:"#9fe5b2"}};function ES(){return{irisRadius:.94,pupilRadius:.22,limbalRingWidth:.06}}function AS(){return{fiberDensity:168,fiberSharpness:1,radialStreakStrength:.98,collaretteStrength:.72,limbalIntensity:1.02,noiseStrength:.28,cryptStrength:.9,furrowStrength:.72,ringContrast:.82,sectorMix:.56,pigmentMottleStrength:.95,spokesStrength:.9,innerRingStrength:.92}}function CS(){return{shimmerSpeed:.16,shimmerStrength:.1,patternFlow:.24,patternRotation:.08}}function RS(){return{enabled:!0,reactivity:1,pupilResponse:.22,shimmerResponse:.35,smoothing:.82}}function PS(){return{enabled:!0,sensitivity:1,pupilMotion:!0,pupilMotionStrength:.12}}function Qp(){return{palettePreset:"hazel",geometry:ES(),detail:AS(),color:Jp.hazel,animation:CS(),audioEffects:RS(),follow:PS(),scale:5}}function gh(i){return Jp[i]}var em=class{scene;camera;renderer;group;irisMesh;irisMaterial;config;uniforms;clock=new Vi;animationFrameId=null;disposed=!1;audioLevel=0;audio;currentState="idle";followTarget=new oe(0,0);followCurrent=new oe(0,0);removePointerMoveHandler=null;lastPointerClientX=null;lastPointerClientY=null;pointerMotionEnergy=0;constructor(i,e,t,n={}){this.scene=i,this.camera=e,this.renderer=t;let s=Qp();this.config={palettePreset:n.palettePreset??s.palettePreset,geometry:{...s.geometry,...n.geometry},detail:{...s.detail,...n.detail},color:{...s.color,...n.color},animation:{...s.animation,...n.animation},audioEffects:{...s.audioEffects,...n.audioEffects},follow:{...s.follow,...n.follow},scale:n.scale??s.scale},n.palettePreset&&(this.config.color={...gh(n.palettePreset),...this.config.color}),this.audio=n.audio,this.group=new Vt,this.group.scale.setScalar(this.config.scale),this.scene.add(this.group),this.createIris(),this.setupPointerFollow(),this.startAnimation()}setupPointerFollow(){if(typeof window>"u")return;let i=this.renderer.domElement,e=t=>{let n=i.getBoundingClientRect();if(n.width<=0||n.height<=0)return;let s=(t.clientX-n.left)/n.width*2-1,r=(t.clientY-n.top)/n.height*2-1,o=.35*this.config.follow.sensitivity;if(this.followTarget.set(Oe.clamp(s*o,-.5,.5),Oe.clamp(r*o,-.5,.5)),this.config.follow.pupilMotion){if(this.lastPointerClientX!==null&&this.lastPointerClientY!==null){let a=t.clientX-this.lastPointerClientX,l=t.clientY-this.lastPointerClientY,c=Math.hypot(a,l);this.pointerMotionEnergy=Math.min(1,this.pointerMotionEnergy+c*.0075)}this.lastPointerClientX=t.clientX,this.lastPointerClientY=t.clientY}};window.addEventListener("pointermove",e,{passive:!0}),this.removePointerMoveHandler=()=>window.removeEventListener("pointermove",e)}createIris(){let i=new Tt(2,2,1,1);this.uniforms={uTime:new W(0),uIrisRadius:new W(this.config.geometry.irisRadius),uPupilRadius:new W(this.config.geometry.pupilRadius),uLimbalRingWidth:new W(this.config.geometry.limbalRingWidth),uFiberDensity:new W(this.config.detail.fiberDensity),uFiberSharpness:new W(this.config.detail.fiberSharpness),uRadialStreakStrength:new W(this.config.detail.radialStreakStrength),uCollaretteStrength:new W(this.config.detail.collaretteStrength),uLimbalIntensity:new W(this.config.detail.limbalIntensity),uNoiseStrength:new W(this.config.detail.noiseStrength),uCryptStrength:new W(this.config.detail.cryptStrength),uFurrowStrength:new W(this.config.detail.furrowStrength),uRingContrast:new W(this.config.detail.ringContrast),uSectorMix:new W(this.config.detail.sectorMix),uPigmentMottleStrength:new W(this.config.detail.pigmentMottleStrength),uSpokesStrength:new W(this.config.detail.spokesStrength),uInnerRingStrength:new W(this.config.detail.innerRingStrength),uShimmerStrength:new W(this.config.animation.shimmerStrength),uPatternFlow:new W(this.config.animation.patternFlow),uPatternRotation:new W(this.config.animation.patternRotation),uBaseColor:new W(new L(this.config.color.base)),uSecondaryColor:new W(new L(this.config.color.secondary)),uAccentColor:new W(new L(this.config.color.accent)),uLimbalColor:new W(new L(this.config.color.limbal)),uCollaretteColor:new W(new L(this.config.color.collarette)),uCryptColor:new W(new L(this.config.color.crypt)),uStreakColor:new W(new L(this.config.color.streak))},this.irisMaterial=new ve({uniforms:this.uniforms,transparent:!0,depthWrite:!1,vertexShader:`
        varying vec2 vPos;
        void main() {
          vPos = position.xy;
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,fragmentShader:`
        varying vec2 vPos;
        uniform float uTime;
        uniform float uIrisRadius;
        uniform float uPupilRadius;
        uniform float uLimbalRingWidth;
        uniform float uFiberDensity;
        uniform float uFiberSharpness;
        uniform float uRadialStreakStrength;
        uniform float uCollaretteStrength;
        uniform float uLimbalIntensity;
        uniform float uNoiseStrength;
        uniform float uCryptStrength;
        uniform float uFurrowStrength;
        uniform float uRingContrast;
        uniform float uSectorMix;
        uniform float uPigmentMottleStrength;
        uniform float uSpokesStrength;
        uniform float uInnerRingStrength;
        uniform float uShimmerStrength;
        uniform float uPatternFlow;
        uniform float uPatternRotation;
        uniform vec3 uBaseColor;
        uniform vec3 uSecondaryColor;
        uniform vec3 uAccentColor;
        uniform vec3 uLimbalColor;
        uniform vec3 uCollaretteColor;
        uniform vec3 uCryptColor;
        uniform vec3 uStreakColor;

        float hash(vec2 p) {
          return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
        }

        float noise(vec2 p) {
          vec2 i = floor(p);
          vec2 f = fract(p);
          float a = hash(i);
          float b = hash(i + vec2(1.0, 0.0));
          float c = hash(i + vec2(0.0, 1.0));
          float d = hash(i + vec2(1.0, 1.0));
          vec2 u = f * f * (3.0 - 2.0 * f);
          return mix(a, b, u.x) + (c - a) * u.y * (1.0 - u.x) + (d - b) * u.x * u.y;
        }

        float fbm(vec2 p) {
          float value = 0.0;
          float amplitude = 0.5;
          for (int i = 0; i < 5; i++) {
            value += amplitude * noise(p);
            p *= 2.01;
            amplitude *= 0.5;
          }
          return value;
        }

        float ringBands(float angle, float radialFlow, float harmonic, float flowMul) {
          return 0.5 + 0.5 * sin(angle * harmonic + radialFlow * flowMul);
        }

        void main() {
          vec2 p = vPos;
          float r = length(p);

          if (r > uIrisRadius) discard;

          float irisSpan = max(0.001, uIrisRadius - uPupilRadius);
          float radial = clamp((r - uPupilRadius) / irisSpan, 0.0, 1.0);
          float invRadial = 1.0 - radial;
          float pupilFeather = irisSpan * 0.08;
          float pupilMask = 1.0 - smoothstep(uPupilRadius - pupilFeather, uPupilRadius + pupilFeather, r);
          float irisMask = 1.0 - pupilMask;

          vec2 pNorm = (r > 0.00001) ? (p / r) : vec2(1.0, 0.0);
          float rot = uTime * uPatternRotation;
          float cs = cos(rot);
          float sn = sin(rot);
          vec2 angleVec = mat2(cs, -sn, sn, cs) * pNorm;
          float angle = atan(angleVec.y, angleVec.x);
          float radialFlow = radial + uTime * (0.06 + uPatternFlow * 0.18);
          vec2 tissueDrift = vec2(
            sin(uTime * 0.37 + angle * 2.3),
            cos(uTime * 0.31 - angle * 2.1)
          ) * (0.03 * (0.4 + 0.6 * uPatternFlow)) * (0.25 + 0.75 * radial);
          vec2 sampleP = p + tissueDrift;
          float noiseWarp = fbm(vec2(
            r * 8.0 + radialFlow * 4.0 + uNoiseStrength * 0.35 + sampleP.x * 2.2,
            angleVec.x * (2.7 + uNoiseStrength * 0.8) + angleVec.y * (1.9 + uNoiseStrength * 0.6)
          )) * 0.3;
          float angleWarp = angle + noiseWarp * 0.6;
          float harmonic = max(1.0, floor(uFiberDensity + 0.5));
          // Non-periodic fiber synthesis: domain-warped radial streak ridges.
          // Avoid strong sinusoidal bands that looked like "snake" lines.
          float angle01 = (angle + 3.141592653589793) / 6.283185307179586;
          float sectorCell = floor(angle01 * 34.0);
          float radialCell = floor(radial * 22.0);
          float sectorRand = hash(vec2(sectorCell, radialCell));
          float radialWarp = (fbm(vec2(
            angleVec.x * 8.0 + radialFlow * 4.0,
            angleVec.y * 8.0 - radialFlow * 3.0
          )) - 0.5) * (0.26 + 0.52 * uNoiseStrength);
          float thetaWarp = (fbm(vec2(
            angleVec.x * 14.0 + radialFlow * 7.0,
            angleVec.y * 14.0 - radialFlow * 6.0
          )) - 0.5) * 0.34;
          float streakCoord = (angleWarp + thetaWarp) * (harmonic * mix(0.72, 1.35, sectorRand));
          float radialCut = radialFlow * (38.0 + 24.0 * sectorRand) + radialWarp * 26.0;
          float fiberCarrier = fbm(vec2(
            cos(streakCoord) * 4.6 + radialCut,
            sin(streakCoord) * 4.6 + radialCut * 0.35
          ));
          float ridgedA = 1.0 - abs(2.0 * fiberCarrier - 1.0);
          float ridgedB = 1.0 - abs(2.0 * fbm(vec2(
            cos(streakCoord * 1.7) * 7.0 + radialCut * 1.3,
            sin(streakCoord * 1.7) * 7.0 - radialCut * 0.8
          )) - 1.0);
          float ridgedC = 1.0 - abs(2.0 * fbm(vec2(
            cos(streakCoord * 2.6) * 10.0 + radialCut * 1.9,
            sin(streakCoord * 2.6) * 10.0 - radialCut * 1.4
          )) - 1.0);
          float fibers = ridgedA * 0.42 + ridgedB * 0.34 + ridgedC * 0.24;
          float fiberSharp = mix(1.45, 0.25, clamp(uFiberSharpness, 0.0, 1.5) / 1.5);
          fibers = pow(clamp(fibers, 0.0, 1.0), fiberSharp);
          float fiberContinuity = smoothstep(0.22, 0.9, fbm(vec2(
            angleVec.x * 15.0 + radialFlow * 19.0,
            angleVec.y * 15.0 - radialFlow * 13.0
          )));
          float microCuts = smoothstep(0.66, 0.95, fbm(vec2(
            angleVec.x * 36.0 + radialFlow * 31.0,
            angleVec.y * 36.0 - radialFlow * 27.0
          )));
          fibers *= mix(0.58, 1.34, fiberContinuity);
          fibers *= (1.0 - microCuts * (0.22 + 0.3 * uNoiseStrength));

          // Crypts and furrows produce dark irregular tear-like details.
          float crypts = fbm(vec2(
            angleVec.x * 11.0 + radialFlow * 3.6,
            angleVec.y * 11.0 + radialFlow * 8.4
          ));
          float furrows = fbm(vec2(
            angleVec.x * 24.0 + radialFlow * 8.0,
            angleVec.y * 24.0 + radialFlow * 17.0
          ));
          float cryptMask = smoothstep(0.54, 0.84, crypts) * smoothstep(0.08, 0.86, radial);
          float furrowMask = smoothstep(0.58, 0.9, furrows) * smoothstep(0.12, 0.96, radial);

          // Collarette: broken ring surrounding pupil with high contrast.
          float collaretteCenter = uPupilRadius + irisSpan * 0.18;
          float collaretteBand = exp(-pow((r - collaretteCenter) / (irisSpan * 0.11), 2.0));
          float collaretteBreakup = fbm(vec2(
            angleVec.x * 8.0 + radialFlow * 5.4,
            angleVec.y * 8.0 + radialFlow * 13.0
          ));
          float collaretteMask = collaretteBand * (0.55 + 0.95 * collaretteBreakup);

          // Limbal ring with organic breakup.
          float limbalBase = smoothstep(uIrisRadius - uLimbalRingWidth, uIrisRadius, r);
          float limbalBreak = 0.68 + 0.5 * fbm(vec2(
            angleVec.x * 6.5 + radialFlow * 3.0,
            angleVec.y * 6.5 + radialFlow * 11.5
          ));
          float limbalMask = limbalBase * limbalBreak;

          // Radial depth variation from pupil to edge.
          float depthBands = 0.5 + 0.5 * sin(
            radialFlow * 22.0 +
            angleVec.x * 1.2 + angleVec.y * 1.0 +
            fbm(vec2(radialFlow * 10.0 + angleVec.x * 3.0, angleVec.y * 4.0 + radialFlow * 2.0)) * 2.0
          );
          float warmSpeckles = smoothstep(0.64, 0.92, fbm(vec2(
            angleVec.x * 26.0 + radialFlow * 22.0,
            angleVec.y * 26.0 + radialFlow * 38.0
          )));

          float sectorTintNoise = fbm(vec2(
            cos(angleWarp) * 2.8 + radial * 1.7 + uTime * 0.08,
            sin(angleWarp) * 2.8 - radial * 1.1 - uTime * 0.05
          ));
          float sectorTint = mix(1.0 - uSectorMix * 0.18, 1.0 + uSectorMix * 0.18, sectorTintNoise);
          float spokeNoise = fbm(vec2(
            cos(angleWarp) * (4.0 + harmonic * 0.25) + radialFlow * 6.0,
            sin(angleWarp) * (4.0 + harmonic * 0.25) - radialFlow * 5.0
          ));
          float spokeRidged = 1.0 - abs(2.0 * spokeNoise - 1.0);
          float spokeMask = smoothstep(0.44, 0.9, spokeRidged) * smoothstep(0.05, 0.96, radial);
          float pigmentMottle = fbm(vec2(
            sampleP.x * (12.0 + uNoiseStrength * 4.0) + radialFlow * 5.0,
            sampleP.y * (12.0 + uNoiseStrength * 4.0) - radialFlow * 4.0
          ));
          float pigmentMask = smoothstep(0.32, 0.82, pigmentMottle) * smoothstep(0.07, 0.99, radial);
          float innerRingCenter = uPupilRadius + irisSpan * 0.11;
          float innerRing = exp(-pow((r - innerRingCenter) / (irisSpan * 0.045), 2.0));
          float innerRingBreak = 0.62 + 0.42 * fbm(vec2(
            angleVec.x * 16.0 + radialFlow * 9.0,
            angleVec.y * 16.0 + radialFlow * 15.0
          ));
          float innerRingMask = innerRing * innerRingBreak;
          float cryptLineMap = smoothstep(0.5, 0.92, crypts) * smoothstep(0.07, 0.9, radial);
          float furrowLineMap = smoothstep(0.54, 0.95, furrows) * smoothstep(0.16, 1.0, radial);

          float shimmer = (sin(uTime * 0.82 + angleWarp * 20.0 + radialFlow * 9.0) * 0.5 + 0.5) * (0.28 + 0.72 * invRadial);
          float microPits = smoothstep(0.62, 0.92, fbm(vec2(
            angleVec.x * 46.0 + radialFlow * 74.0,
            angleVec.y * 46.0 + radialFlow * 89.0
          )));
          float poreGrain = fbm(vec2(
            angleVec.x * 82.0 + radialFlow * 31.0,
            angleVec.y * 82.0 - radialFlow * 27.0
          ));
          float poreMask = smoothstep(0.68, 0.96, poreGrain) * smoothstep(0.14, 0.96, radial);
          float sphincterStriae = smoothstep(0.0, 0.42, invRadial) * smoothstep(0.18, 1.0, fibers);
          float melaninRing = smoothstep(0.72, 1.0, radial);
          float irisShadow = smoothstep(0.0, 0.62, radial) * (0.55 + 0.45 * (0.5 + 0.5 * pNorm.y));

          vec3 color = mix(uSecondaryColor, uBaseColor, pow(radial, 0.85));
          color = mix(color, uStreakColor, fibers * uRadialStreakStrength * (0.18 + 0.46 * invRadial));
          color = mix(color, uSecondaryColor, fibers * (0.1 + 0.2 * (1.0 - sectorRand)));
          color = mix(color, uAccentColor, warmSpeckles * 0.26);
          color += (depthBands - 0.5) * (0.16 + 0.26 * uRingContrast);
          color = mix(color, uCollaretteColor, collaretteMask * uCollaretteStrength * 0.92);
          color += warmSpeckles * uNoiseStrength * 0.42 * uAccentColor;
          color = mix(color, uCryptColor, cryptMask * uCryptStrength * 0.78);
          color = mix(color, uStreakColor, spokeMask * uSpokesStrength * 0.98);
          color = mix(color, uAccentColor, pigmentMask * uPigmentMottleStrength * 0.74);
          color = mix(color, uLimbalColor, innerRingMask * uInnerRingStrength * 0.86);
          color = mix(color, uCryptColor, cryptLineMap * uCryptStrength * 0.66);
          color -= furrowLineMap * (0.05 + 0.24 * uFurrowStrength);
          color -= furrowMask * (0.07 + 0.28 * uFurrowStrength);
          color -= melaninRing * 0.18;
          color += uCollaretteColor * (0.08 + 0.3 * uCollaretteStrength) * sphincterStriae;
          color += shimmer * uShimmerStrength * 0.06;
          color -= microPits * 0.11 * (0.65 + 0.45 * uNoiseStrength);
          color -= poreMask * 0.07;
          color *= sectorTint;
          color = mix(color, uLimbalColor, limbalMask * uLimbalIntensity);
          color *= 0.88 + 0.12 * irisShadow;

          // Slight center darkening and peripheral falloff for natural depth.
          float innerShade = smoothstep(uPupilRadius, uPupilRadius + irisSpan * 0.28, r);
          float outerShade = 1.0 - smoothstep(uIrisRadius - irisSpan * 0.25, uIrisRadius, r);
          color *= 0.88 + 0.12 * innerShade;
          color *= 0.86 + 0.14 * outerShade;
          color = clamp(color, 0.0, 1.0);

          // Add a thin corneal sheen and catchlights so the iris reads less "flat".
          float cornea = sqrt(max(0.0, 1.0 - clamp((r / uIrisRadius) * (r / uIrisRadius), 0.0, 1.0)));
          vec3 normal = normalize(vec3(pNorm * sqrt(max(0.0, 1.0 - cornea * cornea)), cornea));
          vec3 lightA = normalize(vec3(-0.28, 0.42, 0.86));
          vec3 lightB = normalize(vec3(0.34, -0.22, 0.9));
          vec3 viewDir = vec3(0.0, 0.0, 1.0);
          float fresnel = pow(1.0 - max(dot(normal, viewDir), 0.0), 2.6);
          float specA = pow(max(dot(normal, lightA), 0.0), 72.0);
          float specB = pow(max(dot(normal, lightB), 0.0), 120.0) * 0.68;
          float corneaHighlight = (specA + specB) * (0.18 + 0.2 * (0.5 + 0.5 * sin(uTime * 0.32)));

          vec3 pupilColor = vec3(0.018, 0.018, 0.02);
          pupilColor += vec3(0.012, 0.01, 0.008) * (1.0 - cornea);
          vec3 mixed = mix(pupilColor, color, irisMask);
          mixed += vec3(0.82, 0.88, 0.96) * corneaHighlight * (0.3 + 0.7 * irisMask);
          mixed += vec3(0.06, 0.09, 0.14) * fresnel * (0.45 + 0.55 * irisMask);

          gl_FragColor = vec4(clamp(mixed, 0.0, 1.0), 1.0);
        }
      `}),this.irisMesh=new Xe(i,this.irisMaterial),this.group.add(this.irisMesh)}startAnimation(){let i=_i(),e=t=>{this.disposed||(this.animationFrameId=requestAnimationFrame(e),i(t)&&(this.update(),this.renderer.render(this.scene,this.camera)))};e()}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}update(i){if(this.disposed)return;let e=Math.min(i??this.clock.getDelta(),.05);this.uniforms.uTime.value+=e*(.5+this.config.animation.shimmerSpeed);let t=this.uniforms.uTime.value,n=Math.sin(t*.42)*.02+Math.sin(t*.93)*.008,s=Math.cos(t*.39)*.017+Math.sin(t*.88)*.007;this.config.follow.enabled?(this.followCurrent.lerp(this.followTarget,.11),this.irisMesh.rotation.y=this.followCurrent.x+n*.45,this.irisMesh.rotation.x=this.followCurrent.y+s*.45):(this.followTarget.set(n,s),this.followCurrent.lerp(this.followTarget,.15),this.irisMesh.rotation.y=this.followCurrent.x,this.irisMesh.rotation.x=this.followCurrent.y),this.irisMesh.rotation.z=Math.sin(t*.31)*(.006+this.config.animation.patternRotation*.04),this.config.follow.pupilMotion?this.pointerMotionEnergy*=.93:this.pointerMotionEnergy=0;let r=this.config.follow.pupilMotion?this.pointerMotionEnergy*this.config.follow.pupilMotionStrength:0,o=this.config.geometry.pupilRadius;if(this.config.audioEffects.enabled){let a=!1;if(this.audio){let h=this.getBandLevels(this.audio.getFrequencyData());a=h.bass>.01||h.mid>.01||h.high>.01,this.setAudioLevels(h.bass,h.mid,h.high)}if(!a&&this.currentState==="speaking"){let h=this.uniforms.uTime.value,d=.16+(Math.sin(h*11)*.5+.5)*.34;this.audioLevel=Oe.lerp(this.audioLevel,d,.24)}let l=Math.pow(Oe.clamp(this.audioLevel,0,1),.72),c=o+l*this.config.audioEffects.pupilResponse*.9+r;this.uniforms.uPupilRadius.value=Oe.clamp(c,.12,.5),this.uniforms.uShimmerStrength.value=this.config.animation.shimmerStrength+l*this.config.audioEffects.shimmerResponse}else this.uniforms.uPupilRadius.value=Oe.clamp(o+r,.12,.5)}getBandLevels(i){let e=i.length;if(!e)return{bass:0,mid:0,high:0};let t=Math.max(1,Math.floor(e*.12)),n=Math.max(t+1,Math.floor(e*.45)),s=0,r=0,o=0;for(let h=0;h<e;h++){let d=(i[h]??0)/255;h<t?s+=d:h<n?r+=d:o+=d}let a=t,l=Math.max(1,n-t),c=Math.max(1,e-n);return{bass:s/a,mid:r/l,high:o/c}}setState(i){this.currentState=i,i==="listening"?(this.setShimmerStrength(.22),this.setPatternFlow(.36)):i==="thinking"?(this.setShimmerStrength(.28),this.setShimmerSpeed(.36),this.setPatternRotation(.2),this.setPatternFlow(.48)):i==="speaking"?(this.setShimmerStrength(.3),this.setPatternFlow(.62)):(this.setShimmerStrength(.18),this.setShimmerSpeed(.28),this.setPatternRotation(.08),this.setPatternFlow(.24))}setPalettePreset(i){this.config.palettePreset=i,this.setColors(gh(i))}setColors(i){this.config.color={...this.config.color,...i},this.uniforms.uBaseColor.value.set(this.config.color.base),this.uniforms.uSecondaryColor.value.set(this.config.color.secondary),this.uniforms.uAccentColor.value.set(this.config.color.accent),this.uniforms.uLimbalColor.value.set(this.config.color.limbal),this.uniforms.uCollaretteColor.value.set(this.config.color.collarette),this.uniforms.uCryptColor.value.set(this.config.color.crypt),this.uniforms.uStreakColor.value.set(this.config.color.streak)}setIrisRadius(i){this.config.geometry.irisRadius=i,this.uniforms.uIrisRadius.value=i}setPupilRadius(i){this.config.geometry.pupilRadius=i,this.uniforms.uPupilRadius.value=i}setLimbalRingWidth(i){this.config.geometry.limbalRingWidth=i,this.uniforms.uLimbalRingWidth.value=i}setFiberDensity(i){this.config.detail.fiberDensity=i,this.uniforms.uFiberDensity.value=i}setFiberSharpness(i){this.config.detail.fiberSharpness=i,this.uniforms.uFiberSharpness.value=i}setRadialStreakStrength(i){this.config.detail.radialStreakStrength=i,this.uniforms.uRadialStreakStrength.value=i}setCollaretteStrength(i){this.config.detail.collaretteStrength=i,this.uniforms.uCollaretteStrength.value=i}setLimbalIntensity(i){this.config.detail.limbalIntensity=i,this.uniforms.uLimbalIntensity.value=i}setNoiseStrength(i){this.config.detail.noiseStrength=i,this.uniforms.uNoiseStrength.value=i}setCryptStrength(i){this.config.detail.cryptStrength=i,this.uniforms.uCryptStrength.value=i}setFurrowStrength(i){this.config.detail.furrowStrength=i,this.uniforms.uFurrowStrength.value=i}setRingContrast(i){this.config.detail.ringContrast=i,this.uniforms.uRingContrast.value=i}setSectorMix(i){this.config.detail.sectorMix=i,this.uniforms.uSectorMix.value=i}setPigmentMottleStrength(i){this.config.detail.pigmentMottleStrength=i,this.uniforms.uPigmentMottleStrength.value=i}setSpokesStrength(i){this.config.detail.spokesStrength=i,this.uniforms.uSpokesStrength.value=i}setInnerRingStrength(i){this.config.detail.innerRingStrength=i,this.uniforms.uInnerRingStrength.value=i}setShimmerSpeed(i){this.config.animation.shimmerSpeed=i}setShimmerStrength(i){this.config.animation.shimmerStrength=i,this.uniforms.uShimmerStrength.value=i}setPatternFlow(i){this.config.animation.patternFlow=i,this.uniforms.uPatternFlow.value=i}setPatternRotation(i){this.config.animation.patternRotation=i,this.uniforms.uPatternRotation.value=i}setScale(i){this.config.scale=i,this.group.scale.setScalar(i)}setFollowEnabled(i){this.config.follow.enabled=i}setFollowSensitivity(i){this.config.follow.sensitivity=i}setFollowPupilMotion(i){this.config.follow.pupilMotion=i,i||(this.pointerMotionEnergy=0,this.lastPointerClientX=null,this.lastPointerClientY=null)}setFollowPupilMotionStrength(i){this.config.follow.pupilMotionStrength=Oe.clamp(i,0,.35)}setAudioEnabled(i){this.config.audioEffects.enabled=i}setAudioReactivity(i){this.config.audioEffects.reactivity=i}setPupilResponse(i){this.config.audioEffects.pupilResponse=i}setShimmerResponse(i){this.config.audioEffects.shimmerResponse=i}setAudioSmoothing(i){this.config.audioEffects.smoothing=i}setAudioLevels(i,e,t){let n=(i*.45+e*.35+t*.2)*this.config.audioEffects.reactivity,s=this.config.audioEffects.smoothing;this.audioLevel=Oe.lerp(this.audioLevel,n,1-s)}getScale(){return this.config.scale}getConfig(){return JSON.parse(JSON.stringify(this.config))}getMesh(){return this.irisMesh}dispose(){this.disposed||(this.disposed=!0,this.stopAnimation(),this.removePointerMoveHandler?.(),this.removePointerMoveHandler=null,this.irisMesh.geometry.dispose(),this.irisMaterial.dispose(),this.group.remove(this.irisMesh),this.scene.remove(this.group))}};var IS={"holo-cyan":{primary:"#3ef2ff",secondary:"#127f8c",accent:"#e8ffff",alert:"#ff3d6e",background:"#010b0e",backgroundGlow:"#06343d"},"neon-violet":{primary:"#46c4ff",secondary:"#9a35ff",accent:"#d4f6ff",alert:"#ff3fc0",background:"#04020c",backgroundGlow:"#1c0a3c"},"arc-white":{primary:"#a8e2ff",secondary:"#2f6fa8",accent:"#ffffff",alert:"#ffb347",background:"#02060c",backgroundGlow:"#0c2238"},"alert-amber":{primary:"#ffb23d",secondary:"#8f4c14",accent:"#fff2d8",alert:"#ff3b30",background:"#0b0502",backgroundGlow:"#2c1606"}};function dl(i){return{...IS[i]}}function tm(){return{palettePreset:"holo-cyan",color:dl("holo-cyan"),intensity:1,reactivity:1,rotationSpeed:1,parallax:1,quality:"high",backdrop:!0,labels:!0,title:"J.A.R.V.I.S.",scale:1,panels:!0,grid:!0,depth:1}}var vh={low:{dust:450,bokeh:0,sparks:96,bloomScale:.75,grain:!1},medium:{dust:1300,bokeh:16,sparks:192,bloomScale:.9,grain:!1},high:{dust:2400,bokeh:26,sparks:320,bloomScale:1,grain:!0}};var DS=100;function qn(i,e){return e<=0?1:1-Math.exp(-i/e)}function fl(i){return i<0?0:i>1?1:i}var xh=class{bandCount;minHz;maxHz;noiseFloor;levelAttackMs;levelReleaseMs;bandAttackMs;bandReleaseMs;onsetRefractoryMs;raw;sorted;previousRaw;smoothed;ranges;rangesKey="";level=0;bass=0;mid=0;high=0;peak=.5;fluxMean=0;sinceOnsetMs=Number.POSITIVE_INFINITY;sinceActiveMs=Number.POSITIVE_INFINITY;peakHz=0;constructor(i={}){this.bandCount=Math.max(8,Math.floor(i.bandCount??64)),this.minHz=i.minHz??90,this.maxHz=i.maxHz??7500,this.noiseFloor=i.noiseFloor??.3,this.levelAttackMs=i.levelAttackMs??22,this.levelReleaseMs=i.levelReleaseMs??170,this.bandAttackMs=i.bandAttackMs??16,this.bandReleaseMs=i.bandReleaseMs??130,this.onsetRefractoryMs=i.onsetRefractoryMs??110,this.raw=new Float32Array(this.bandCount),this.sorted=new Float32Array(this.bandCount),this.previousRaw=new Float32Array(this.bandCount),this.smoothed=new Float32Array(this.bandCount),this.ranges=new Int32Array(this.bandCount*2)}reset(){this.raw.fill(0),this.previousRaw.fill(0),this.smoothed.fill(0),this.level=0,this.bass=0,this.mid=0,this.high=0,this.peak=.5,this.fluxMean=0,this.sinceOnsetMs=Number.POSITIVE_INFINITY,this.sinceActiveMs=Number.POSITIVE_INFINITY,this.peakHz=0}analyze(i,e,t){let n=Math.min(DS,Math.max(0,t)),s=i.length;if(s===0)return this.decayToSilence(n);let r=e/(2*s);this.ensureRanges(s,r);let o=this.noiseFloor,a=0,l=0,c=0;for(let k=0;k<this.bandCount;k++){let X=this.ranges[k*2],H=this.ranges[k*2+1],te=0;for(let Re=X;Re<H;Re++){let Z=i[Re]??0;Z>te&&(te=Z)}let q=te/255;q>c&&(c=q);let J=fl((q-o)/(1-o));this.raw[k]=J;let ie=k/(this.bandCount-1),Se=ie<.08?.55:ie>.78?.45:1;a+=J*Se,l+=Se}this.sorted.set(this.raw),this.sorted.sort();let h=Math.max(1,Math.floor(this.bandCount/4)),d=0;for(let k=this.bandCount-h;k<this.bandCount;k++)d+=this.sorted[k];let u=(l>0?a/l:0)*.4+d/h*.6,f=qn(n,4e3);this.peak=Math.max(u,this.peak+(.22-this.peak)*f);let g=Math.min(2.6,Math.max(1,.8/Math.max(this.peak,.12))),x=0;for(let k=0;k<this.bandCount;k++){let X=this.raw[k]-this.previousRaw[k];X>0&&(x+=X),this.previousRaw[k]=this.raw[k]}x/=this.bandCount;let m=this.fluxMean*1.65+.011;this.fluxMean+=(x-this.fluxMean)*qn(n,450),this.sinceOnsetMs+=n;let p=0;x>m&&u>.06&&this.sinceOnsetMs>=this.onsetRefractoryMs&&(p=fl(.35+(x-m)*9),this.sinceOnsetMs=0);let y=fl(u*g);this.level+=(y-this.level)*qn(n,y>this.level?this.levelAttackMs:this.levelReleaseMs);let E=Math.sqrt(g),_=qn(n,this.bandAttackMs),T=qn(n,this.bandReleaseMs),w=0,v=0,S=0,I=Math.floor(this.bandCount*.22),R=Math.floor(this.bandCount*.66);for(let k=0;k<this.bandCount;k++){let X=fl(this.raw[k]*E),H=this.smoothed[k],te=H+(X-H)*(X>H?_:T);this.smoothed[k]=te,k<I?w+=te:k<R?v+=te:S+=te}this.bass=w/Math.max(1,I),this.mid=v/Math.max(1,R-I),this.high=S/Math.max(1,this.bandCount-R);let U=Math.max(1,Math.floor(80/r)),F=Math.min(s-1,Math.ceil(1e3/r)),O=-1,C=0;for(let k=U;k<=F;k++){let X=i[k]??0;X>C&&(C=X,O=k)}if(O>=0&&C/255>o){let k=O*r;this.peakHz=this.peakHz===0?k:this.peakHz+(k-this.peakHz)*qn(n,90)}else this.peakHz+=(0-this.peakHz)*qn(n,300),this.peakHz<1&&(this.peakHz=0);return u>.025?this.sinceActiveMs=0:this.sinceActiveMs+=n,{level:this.level,bass:this.bass,mid:this.mid,high:this.high,spectrum:this.smoothed,onset:p,peakHz:this.peakHz,db:c>0?-90+c*80:-90,active:this.sinceActiveMs<300}}decayToSilence(i){let e=qn(i,this.levelReleaseMs);this.level-=this.level*e;for(let t=0;t<this.bandCount;t++)this.smoothed[t]=this.smoothed[t]*(1-e),this.previousRaw[t]=0;return this.bass-=this.bass*e,this.mid-=this.mid*e,this.high-=this.high*e,this.sinceActiveMs+=i,this.sinceOnsetMs+=i,{level:this.level,bass:this.bass,mid:this.mid,high:this.high,spectrum:this.smoothed,onset:0,peakHz:0,db:-90,active:!1}}ensureRanges(i,e){let t=`${i}:${e}`;if(t===this.rangesKey)return;this.rangesKey=t;let n=this.maxHz/this.minHz;for(let s=0;s<this.bandCount;s++){let r=this.minHz*Math.pow(n,s/this.bandCount),o=this.minHz*Math.pow(n,(s+1)/this.bandCount),a=Math.min(i-1,Math.max(0,Math.floor(r/e))),l=Math.min(i,Math.max(a+1,Math.ceil(o/e)));this.ranges[s*2]=a,this.ranges[s*2+1]=l}}};function im(i,e,t){let n=t.length;if(n===0)return;let s=e/(2*n),r=Math.max(0,Math.sin(i*Math.PI*2*4.3))*.65+Math.max(0,Math.sin(i*Math.PI*2*2.7+1.3))*.35,o=.55+.45*Math.max(0,Math.sin(i*.9)),a=Math.pow(r,1.4)*o,l=120+35*Math.sin(i*1.7),c=[{hz:520+140*Math.sin(i*3.1),width:180,gain:1},{hz:1500+400*Math.sin(i*2.3+.7),width:320,gain:.7},{hz:2600+300*Math.sin(i*1.9+2.1),width:420,gain:.45}];for(let h=0;h<n;h++){let d=h*s;if(d<60||d>9e3){t[h]=0;continue}let u=Math.pow(Math.cos(Math.PI*d/l),8),f=0;for(let m of c){let p=(d-m.hz)/m.width;f+=m.gain*Math.exp(-p*p)}let g=.18*Math.exp(-d/4e3),x=a*(.5+.5*u)*Math.min(1,f+g);t[h]=Math.max(0,Math.min(255,Math.round(60+x*175)))}}var so=Math.PI*2;function pl(i){let e=i>>>0;return()=>{e=e+1831565813>>>0;let t=e;return t=Math.imul(t^t>>>15,t|1),t^=t+Math.imul(t^t>>>7,t|61),((t^t>>>14)>>>0)/4294967296}}function Et(i){return{width:.004,z:0,role:"primary",opacity:.6,arcStart:0,arcLength:so,dashCount:0,dashDuty:1,tickCount:0,tickLength:0,tickWidth:.004,majorEvery:0,majorScale:1,nodeCount:0,nodeSize:.02,nodeDensity:1,speed:0,meter:!1,audioGain:.6,bootDelay:0,runners:0,runnerSpeed:1,wall:0,gyroTilt:0,gyroSpeed:0,...i}}function sm(){return[Et({radius:.115,width:.006,z:.3,opacity:.9,audioGain:1.2,bootDelay:.05,runners:1,runnerSpeed:1.6}),Et({radius:.19,width:.012,z:.24,opacity:.75,dashCount:3,dashDuty:.72,speed:.35,audioGain:1,bootDelay:.1,wall:.08}),Et({radius:.265,width:.004,z:.17,opacity:.6,tickCount:72,tickLength:.035,tickWidth:.006,majorEvery:6,majorScale:1.8,speed:-.12,bootDelay:.16,runners:2,runnerSpeed:-.8}),Et({radius:.36,width:.005,z:.11,role:"secondary",opacity:.8,dashCount:48,dashDuty:.5,speed:.22,bootDelay:.22}),Et({radius:.44,width:.003,z:.06,opacity:.5,nodeCount:8,nodeSize:.018,nodeDensity:.8,speed:-.06,bootDelay:.28,runners:2,runnerSpeed:.6}),Et({radius:.47,width:0,z:.02,role:"secondary",opacity:.45,tickCount:12,tickLength:.2,tickWidth:.003,speed:.04,audioGain:.3,bootDelay:.3}),Et({radius:.7,width:.004,z:-.02,opacity:.55,dashCount:160,dashDuty:.32,speed:-.1,bootDelay:.34}),Et({radius:.74,width:.003,z:-.04,role:"secondary",opacity:.6,bootDelay:.36,wall:.22,runners:3,runnerSpeed:.5}),Et({radius:1.06,width:.005,z:.05,opacity:.85,tickCount:180,tickLength:.028,tickWidth:.004,majorEvery:5,majorScale:1.9,speed:.05,audioGain:.8,bootDelay:.45,wall:.14,runners:2,runnerSpeed:-.45}),Et({radius:1.13,width:.014,z:.12,opacity:.8,arcStart:.4,dashCount:3,dashDuty:.8,speed:-.18,audioGain:.9,bootDelay:.55,runners:3,runnerSpeed:.9}),Et({radius:1.22,width:.028,z:.2,opacity:.95,arcStart:Math.PI*.69,arcLength:Math.PI*1.62,dashCount:72,dashDuty:.62,meter:!0,audioGain:0,bootDelay:.62,wall:.06}),Et({radius:1.34,width:.004,z:-.18,role:"secondary",opacity:.75,arcStart:1.1,arcLength:Math.PI*1.4,nodeCount:14,nodeSize:.022,nodeDensity:.7,speed:.07,bootDelay:.7,runners:2,runnerSpeed:.7}),Et({radius:1.4,width:.004,z:0,opacity:.55,tickCount:90,tickLength:.02,tickWidth:.003,majorEvery:9,majorScale:2,speed:.12,bootDelay:.75,runners:2,runnerSpeed:1.1,gyroTilt:.32,gyroSpeed:.11}),Et({radius:1.47,width:.006,z:-.3,opacity:.45,dashCount:240,dashDuty:.28,speed:-.03,bootDelay:.78}),Et({radius:1.56,width:.005,z:0,role:"secondary",opacity:.6,arcStart:.3,arcLength:Math.PI*1.55,speed:-.09,bootDelay:.82,runners:3,runnerSpeed:-.8,gyroTilt:.42,gyroSpeed:-.08}),Et({radius:1.62,width:.003,z:-.45,role:"secondary",opacity:.6,arcStart:2.2,arcLength:Math.PI*.9,tickCount:48,tickLength:-.04,tickWidth:.004,speed:.09,bootDelay:.86}),Et({radius:1.9,width:.004,z:-.65,role:"secondary",opacity:.45,dashCount:5,dashDuty:.86,speed:-.025,audioGain:.3,bootDelay:.95,runners:2,runnerSpeed:.35}),Et({radius:2.35,width:.003,z:-.9,role:"secondary",opacity:.36,arcStart:4.1,arcLength:Math.PI*1.25,tickCount:30,tickLength:.05,tickWidth:.004,speed:.018,audioGain:.2,bootDelay:1.05,runners:1,runnerSpeed:-.25}),Et({radius:2.9,width:.005,z:-1.2,role:"secondary",opacity:.26,dashCount:2,dashDuty:.7,speed:-.012,audioGain:.15,bootDelay:1.15,runners:2,runnerSpeed:.2}),Et({radius:3.6,width:.003,z:-1.5,role:"secondary",opacity:.2,bootDelay:1.25,runners:1,runnerSpeed:-.12}),Et({radius:4.5,width:.004,z:-1.9,role:"secondary",opacity:.14,arcStart:.8,arcLength:Math.PI*1.2,speed:.006,bootDelay:1.35})]}var LS=[.03,.08,.13,.07,.02],nm=[{radius:.775,thickness:.016,cells:220,fill:.6},{radius:.832,thickness:.06,cells:170,fill:.9},{radius:.9,thickness:.085,cells:140,fill:.95},{radius:.962,thickness:.042,cells:180,fill:.82},{radius:.998,thickness:.012,cells:280,fill:.5}];function rm(i=388817){let e=pl(i),t=[];nm.forEach((n,s)=>{let r=so/n.cells,o=0;for(;o<n.cells;){if(e()>n.fill){o+=1;continue}let a=e()<.32?2+Math.floor(e()*2):1,l=r*a*(.6+e()*.35),c=(o+a*.5)*r+(e()-.5)*r*.3;t.push({angle:c,radius:n.radius+(e()-.5)*n.thickness*.35,arc:l,thickness:n.thickness*(.6+e()*.5),row:s,seed:e(),z:(e()-.5)*.05,kind:0,depth:LS[s]*(.55+e()*.9)}),o+=a}});for(let n=0;n<72;n++){let s=.7+e()*.42;t.push({angle:e()*so,radius:s,arc:(.006+e()*.02)/s,thickness:.006+e()*.014,row:e()<.5?0:nm.length-1,seed:e(),z:(e()-.5)*.3,kind:e()<.33?1:0,depth:.008+e()*.02})}return t}var US=[[1,0],[Math.SQRT1_2,Math.SQRT1_2],[0,1],[-Math.SQRT1_2,Math.SQRT1_2],[-1,0],[-Math.SQRT1_2,-Math.SQRT1_2],[0,-1],[Math.SQRT1_2,-Math.SQRT1_2]];function NS(i,e){return(Math.round(Math.atan2(e,i)/(Math.PI/4))%8+8)%8}function om(i=49452){let e=pl(i),t=[],n=[1.38,1.52,1.66,1.95],s=0;for(;t.length<30&&s<400;){s++;let r=e()*so;if(Math.abs(Math.sin(r))<.42)continue;let o=n[Math.floor(e()*n.length)],a=Math.cos(r)*o,l=Math.sin(r)*o,c=[[a,l]],h=.12+e()*.38;a+=Math.cos(r)*h,l+=Math.sin(r)*h,c.push([a,l]);let d=NS(Math.cos(r),Math.sin(r)),u=1+Math.floor(e()*2);for(let f=0;f<u;f++){d=(d+(e()<.5?1:7)+(e()<.3?1:0))%8;let[g,x]=US[d],m=.25+e()*.9,p=a+g*m,y=l+x*m;if(Math.hypot(p,y)>4.3||Math.hypot(p,y)<1.4)break;a=p,l=y,c.push([a,l])}t.push({points:c,width:e()<.2?.009:.005,boost:.6+e()*.6,seed:e(),pad:e()<.75})}return t.push({points:[[-1.28,-.98],[-2.4,-.98],[-4.2,-.98]],width:.016,boost:1.5,seed:.37,pad:!1}),t.push({points:[[1.3,1.02],[2.2,1.02],[3.6,1.02]],width:.007,boost:.7,seed:.81,pad:!1}),t}function am(i){if(i==="wide"){let e=150*Math.PI/180,t=-25*Math.PI/180,n=Math.cos(e)*1.25,s=Math.sin(e)*1.25,r=Math.cos(t)*1.25,o=Math.sin(t)*1.25;return[{points:[[n,s],[-1.66,s]],width:.005,boost:1.1,seed:.13,pad:!0},{points:[[r,o],[1.66,o]],width:.005,boost:1.1,seed:.57,pad:!0}]}return[{points:[[0,1.25],[0,1.5]],width:.005,boost:1.1,seed:.13,pad:!0},{points:[[0,-1.25],[0,-1.5]],width:.005,boost:1.1,seed:.57,pad:!0}]}function yh(i){return i==="wide"?{title:{x:-2.22,y:.625,width:1.1,height:.44,align:"right"},telemetry:{x:2.22,y:-.528,width:1.1,height:.5,align:"left"}}:{title:{x:0,y:1.79,width:1.5,height:.44,align:"center"},telemetry:{x:0,y:-1.82,width:1.5,height:.5,align:"center"}}}function lm(){let i=e=>({shape:"caret",x:Math.cos(e)*1.29,y:Math.sin(e)*1.29,z:.1,width:.032,height:.026,rotation:e-Math.PI/2,role:"primary",opacity:.85});return[{shape:"bracket",x:0,y:1.085,z:.08,width:.12,height:.05,rotation:0,role:"primary",opacity:1},{shape:"square",x:1.035,y:-.02,z:.06,width:.03,height:.022,rotation:0,role:"accent",opacity:1},i(Math.PI/4),i(3*Math.PI/4),i(5*Math.PI/4),i(7*Math.PI/4)]}function cm(i,e=53335){let t=pl(e),n=[];for(let s=0;s<i;s++){let r=.35+Math.pow(t(),.75)*4.6,o=t()*so;n.push({x:r,y:o,z:(t()-.6)*3.4,seed:t(),kind:t()<.05?1:0,stream:t()<.42?1:0})}return n}function hm(i,e=45262){let t=pl(e),n=[];for(let s=0;s<i;s++){let r=t()<.72,o=(t()-.5)*9,a=r?-1.2-t()*2.4:(t()-.5)*6;if(Math.hypot(o,a)<2){let l=Math.atan2(a,o);o=Math.cos(l)*2.2,a=Math.sin(l)*2.2}n.push({x:o,y:a,z:t()<.7?.9+t()*2.2:-1.5-t()*1.8,seed:t(),kind:t()<.16?1:0})}return n}var Mi=`
  #define TAU 6.28318530718
  #define PI 3.14159265359

  float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
  }

  float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
  }

  // Coverage of a band of the given half-width at distance d, given the pixel size.
  float aaBand(float d, float halfWidth, float px) {
    float w = max(halfWidth, px * 0.5);
    float coverage = 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, d);
    return coverage * clamp(halfWidth / w, 0.0, 1.0);
  }

  // A light comet travelling around a circle: sharp head, exponential tail behind it.
  // along: 0..1 around the circle; count: comets per turn; phase: integrated flow; speed:
  // signed turns per unit of phase.
  float comet(float along, float count, float phase, float speed, float seed) {
    if (count < 0.5) return 0.0;
    float dir = speed < 0.0 ? -1.0 : 1.0;
    float f = fract(dir * along * count - phase * abs(speed) + seed);
    return pow(f, 26.0);
  }
`,_h=`
  varying vec2 vPos;
  void main() {
    vPos = position.xy;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,um=`
  precision highp float;
  ${Mi}

  varying vec2 vPos;

  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uRadius;
  uniform float uWidth;
  uniform float uArcStart;
  uniform float uArcLength;
  uniform float uReveal;
  uniform float uDashCount;
  uniform float uDashDuty;
  uniform float uTickCount;
  uniform float uTickLength;
  uniform float uTickWidth;
  uniform float uMajorEvery;
  uniform float uMajorScale;
  uniform float uNodeCount;
  uniform float uNodeSize;
  uniform float uNodeDensity;
  uniform float uMeter;      // 1 for the voice meter ring
  uniform float uMeterValue; // 0..1 lit fraction
  uniform float uChase;      // 0..1 thinking chase amount
  uniform float uTime;
  uniform float uGain;
  uniform float uSeed;
  uniform float uRunners;
  uniform float uRunnerSpeed;
  uniform float uFlowPhase;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  void main() {
    float r = length(vPos);
    float px = length(fwidth(vPos));
    float angle = atan(vPos.y, vPos.x);

    // Position along the arc, measured from its start.
    float rel = mod(angle - uArcStart, TAU);
    float arcLength = uArcLength * uReveal;
    if (rel > arcLength + 0.001) discard;
    float isFull = step(TAU - 0.001, arcLength);
    float endFade = smoothstep(0.0, 0.035, rel) * smoothstep(0.0, 0.035, arcLength - rel);
    endFade = mix(endFade, 1.0, isFull);

    float along = rel / TAU; // 0..1 around the full circle
    float pxAngular = px / max(r * TAU, 1e-4); // one pixel, in "turns"
    float dr = abs(r - uRadius);

    // Main line, optionally dashed.
    float solid = uWidth > 0.0 ? aaBand(dr, uWidth * 0.5, px) : 0.0;
    float line = solid;
    float segmentIndex = 0.0;
    if (uDashCount > 0.5) {
      float u = along * uDashCount;
      segmentIndex = floor(u);
      float f = fract(u);
      float fw = pxAngular * uDashCount;
      float dash = smoothstep(0.0, fw, f) * (1.0 - smoothstep(uDashDuty - fw, uDashDuty, f));
      line *= dash;
    }

    // Tick marks.
    float ticks = 0.0;
    if (uTickCount > 0.5) {
      float t = along * uTickCount;
      float index = floor(t + 0.5);
      float distanceAcross = abs(t - index) / uTickCount * TAU * r;
      float isMajor = 0.0;
      if (uMajorEvery > 0.5 && mod(index, uMajorEvery) < 0.5) isMajor = 1.0;
      float len = uTickLength * mix(1.0, uMajorScale, isMajor);
      float lo = min(uRadius, uRadius + len);
      float hi = max(uRadius, uRadius + len);
      float radial = smoothstep(lo - px, lo, r) * (1.0 - smoothstep(hi, hi + px, r));
      ticks = radial * aaBand(distanceAcross, uTickWidth * 0.5 * mix(1.0, 1.5, isMajor), px);
      ticks *= mix(0.7, 1.0, isMajor);
    }

    // Circuit nodes: small outlined rectangles sitting on the line.
    float nodes = 0.0;
    if (uNodeCount > 0.5) {
      float n = along * uNodeCount;
      float index = floor(n + 0.5);
      float present = step(1.0 - uNodeDensity, hash11(index * 7.13 + uSeed * 31.7));
      vec2 q = vec2(abs(n - index) / uNodeCount * TAU * r, dr);
      vec2 d = q - vec2(uNodeSize, uNodeSize * 0.42);
      float sdf = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
      float outline = aaBand(abs(sdf), max(uWidth, 0.003) * 0.5, px);
      float fill = (1.0 - smoothstep(-px, px, sdf)) * 0.3;
      nodes = present * max(outline, fill);
    }

    float energy = max(max(line, ticks), nodes);

    // Voice meter / thinking chase.
    float hot = 0.0;
    if (uMeter > 0.5) {
      float segments = max(1.0, uDashCount * (uArcLength / TAU));
      float position = segmentIndex / segments;
      float lit = step(position, uMeterValue);
      float head = fract(uTime * 0.55);
      float trail = fract(head - position);
      float chase = exp(-trail * 7.0) * uChase;
      float flicker = step(0.965, hash11(segmentIndex * 3.7 + floor(uTime * 14.0)));
      energy *= mix(0.16, 1.0, max(max(lit, chase), flicker * 0.6));
      hot = max(lit * smoothstep(0.75, 1.0, uMeterValue), chase * 0.6);
    }

    // Light comets: ride the line (dashes included) with a soft halo that bridges the gaps,
    // so the light reads as travelling through the structure.
    float c = comet(along, uRunners, uFlowPhase, uRunnerSpeed, uSeed);
    float halo = aaBand(dr, max(uWidth, 0.003) * 2.2 + 0.004, px) * 0.35;
    float runner = c * (max(line, ticks * 0.7) * 2.4 + halo + nodes * 0.8);
    hot = max(hot, c);

    // Radial energy wave rolling outward through every ring.
    float wave = 1.0 + uWaveAmp * sin(uRadius * 7.0 - uWavePhase);

    energy = (energy * wave + runner) * endFade * uOpacity * uGain;
    vec3 colour = mix(uColor, uHot, clamp(hot, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,dm=`
  varying vec3 vLocal;
  varying vec3 vViewNormal;
  void main() {
    vLocal = position;
    vViewNormal = normalize(normalMatrix * normal);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,fm=`
  precision highp float;
  ${Mi}

  varying vec3 vLocal;
  varying vec3 vViewNormal;

  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uHeight;
  uniform float uArcStart;
  uniform float uArcLength;
  uniform float uReveal;
  uniform float uDashCount;
  uniform float uDashDuty;
  uniform float uRunners;
  uniform float uRunnerSpeed;
  uniform float uFlowPhase;
  uniform float uSeed;
  uniform float uGain;
  uniform float uWaveAmp;
  uniform float uWavePhase;
  uniform float uRadius;

  void main() {
    float angle = atan(vLocal.y, vLocal.x);
    float rel = mod(angle - uArcStart, TAU);
    float arcLength = uArcLength * uReveal;
    if (rel > arcLength + 0.001) discard;
    float along = rel / TAU;

    // 0 at the back rim, 1 at the front rim (the ring plane).
    float h = clamp(vLocal.z / uHeight + 0.5, 0.0, 1.0);
    float px = fwidth(h);
    float frontRim = 1.0 - smoothstep(0.0, max(px * 1.5, 0.04), 1.0 - h);
    float backRim = 1.0 - smoothstep(0.0, max(px * 1.5, 0.04), h);
    float fill = 0.04 + 0.22 * h * h * h;

    float dash = 1.0;
    if (uDashCount > 0.5) {
      float f = fract(along * uDashCount);
      float fw = fwidth(along * uDashCount);
      dash = smoothstep(0.0, fw, f) * (1.0 - smoothstep(uDashDuty - fw, uDashDuty, f));
    }

    // Walls are glass: brightest where seen at a grazing angle, nearly invisible face-on.
    float grazing = 1.0 - abs(vViewNormal.z);
    float body = (frontRim * 0.9 + backRim * 0.5 + fill * (0.4 + grazing)) * dash;

    float c = comet(along, uRunners, uFlowPhase, uRunnerSpeed, uSeed);
    float wave = 1.0 + uWaveAmp * sin(uRadius * 7.0 - uWavePhase);

    float energy = (body * wave + c * (frontRim * 2.0 + fill * 2.5)) * uOpacity * uGain;
    vec3 colour = mix(uColor, uHot, clamp(c, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,pm=`
  ${Mi}

  attribute vec4 aBlock; // angle, radius, arc, thickness
  attribute vec4 aMeta;  // row, seed, z, kind
  attribute float aDepth;

  uniform sampler2D uSpectrum;
  uniform float uTime;
  uniform float uRotation;
  uniform float uReactivity;
  uniform float uLevel;
  uniform float uFocus;
  uniform float uBoot;
  uniform float uRowCount;
  uniform float uPointerAngle;
  uniform float uPointerNear;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  varying vec2 vUv;
  varying float vSeed;
  varying float vEnergy;
  varying float vKind;
  varying float vVisible;
  varying float vFace;
  varying float vDepthT;
  varying float vWave;

  void main() {
    float worldAngle = aBlock.x + uRotation;
    // Mirror around the vertical axis: 0 at 12 o'clock, 1 at 6 o'clock.
    float fromTop = abs(atan(sin(worldAngle - PI * 0.5), cos(worldAngle - PI * 0.5))) / PI;
    float spectrum = texture2D(uSpectrum, vec2(0.015 + fromTop * 0.97, 0.5)).r;

    // Blocks under the pointer lift toward it.
    float toPointer = atan(sin(worldAngle - uPointerAngle), cos(worldAngle - uPointerAngle));
    float near = exp(-toPointer * toPointer * 30.0) * uPointerNear;

    float drive = spectrum * uReactivity;
    float rowOut = aMeta.x / max(1.0, uRowCount - 1.0); // 0 inner .. 1 outer
    float push = (drive + near * 0.4) * (0.02 + 0.09 * rowOut);
    float jitter = (hash11(aMeta.y * 91.7 + floor(uTime * 9.0)) - 0.5) * 0.008 * uLevel;

    float thickness = aBlock.w * (1.0 + drive * 0.7);
    float radius = (aBlock.y + push + jitter) * uFocus + position.y * thickness;
    // Minus keeps the box right-handed after the polar mapping, so front-face culling holds.
    float angle = aBlock.x - position.x * aBlock.z;
    // Extrusion toward the camera: the voice raises the reactor into a 3D equaliser.
    float depth = aDepth * (1.0 + drive * 2.8 + near * 2.2) * (0.3 + 0.7 * uBoot);
    float z = aMeta.z + (position.z + 0.5) * depth;

    // Boot: blocks are drawn in as a sweep that starts at 12 o'clock and runs clockwise.
    float sweep = mod(PI * 0.5 - aBlock.x, TAU) / TAU;
    vVisible = smoothstep(sweep, sweep + 0.06, uBoot * 1.06);

    vec3 p = vec3(cos(angle) * radius, sin(angle) * radius, z);
    vUv = uv;
    vSeed = aMeta.y;
    vEnergy = clamp(drive + near * 0.5, 0.0, 1.6);
    vKind = aMeta.w;
    vFace = abs(normal.z);
    vDepthT = position.z + 0.5;
    vWave = 1.0 + uWaveAmp * sin(aBlock.y * 7.0 - uWavePhase);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
  }
`,mm=`
  precision highp float;
  ${Mi}

  uniform vec3 uPrimary;
  uniform vec3 uHot;
  uniform vec3 uAlert;
  uniform float uTime;
  uniform float uGain;

  varying vec2 vUv;
  varying float vSeed;
  varying float vEnergy;
  varying float vKind;
  varying float vVisible;
  varying float vFace;
  varying float vDepthT;
  varying float vWave;

  void main() {
    // Edge anti-aliasing in UV space.
    vec2 fw = fwidth(vUv) * 1.25;
    vec2 edge = smoothstep(vec2(0.0), fw, vUv) * smoothstep(vec2(0.0), fw, 1.0 - vUv);
    float coverage = edge.x * edge.y;

    // Box edges glow like a hologram wireframe.
    float rim = max(abs(vUv.x - 0.5), abs(vUv.y - 0.5)) * 2.0;
    float edges = smoothstep(0.62, 1.0, rim);

    float body;
    if (vFace > 0.5) {
      // Front/back faces: data cells that re-roll at a per-block rate.
      vec2 cell = floor(vUv * vec2(9.0, 3.0));
      float rate = 5.0 + vSeed * 11.0;
      float data = hash21(cell + vSeed * 17.0 + floor(uTime * rate));
      body = mix(0.62, 1.0, data) * (0.8 + 0.35 * edges);
    } else {
      // Sides: dimmer, fading toward the back so the depth reads as light falling off.
      body = (0.06 + 0.26 * vDepthT * vDepthT) * (0.5 + 0.9 * edges);
    }

    float flicker = 0.8 + 0.2 * sin(uTime * (2.5 + vSeed * 7.0) + vSeed * 40.0);
    float spark = step(0.985, hash11(vSeed * 91.0 + floor(uTime * 4.0)));
    float hot = clamp(smoothstep(0.7, 1.25, vEnergy) + spark, 0.0, 1.0);

    vec3 colour = mix(uPrimary, uHot, hot * 0.6);
    colour = mix(colour, uAlert, vKind);

    float energy = body * flicker * vWave * (0.95 + vEnergy * 0.85 + spark * 1.5) * uGain;
    energy *= coverage * vVisible * mix(1.0, 0.8, vKind);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,gm=`
  attribute float aSeed;
  uniform float uTime;
  uniform float uRadius;
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uDistance;
  uniform float uLevel;
  uniform float uReveal;
  varying float vAlpha;
  void main() {
    vec3 p = position * uRadius * (1.0 + uLevel * 0.06);
    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * mv;
    // Points on the near hemisphere are brighter: depth you can read without moving.
    float facing = normalize(mat3(modelViewMatrix) * position).z * 0.5 + 0.5;
    // A scan band sweeping pole to pole.
    float scan = exp(-pow((position.y - sin(uTime * 0.55)) * 7.0, 2.0));
    float twinkle = 0.75 + 0.25 * sin(uTime * 2.0 + aSeed * 50.0);
    // Revealed from the equator outward.
    float reveal = smoothstep(abs(position.y) - 0.1, abs(position.y), uReveal * 1.1);
    gl_PointSize = uSize * uPixelRatio * (uDistance / max(-mv.z, 0.1)) * (0.8 + scan * 0.6);
    vAlpha = (0.12 + 0.88 * facing * facing) * twinkle * (1.0 + scan * 1.8 + uLevel * 0.8) * reveal;
  }
`,vm=`
  precision highp float;
  uniform vec3 uColor;
  uniform float uOpacity;
  varying float vAlpha;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    float core = 1.0 - smoothstep(0.15, 0.5, d);
    float energy = core * vAlpha * uOpacity;
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`,xm=_h,ym=`
  precision highp float;
  ${Mi}

  varying vec2 vPos;

  uniform vec3 uPrimary;
  uniform vec3 uSecondary;
  uniform vec3 uHot;
  uniform float uTime;
  uniform float uCore;
  uniform float uSweep;
  uniform float uSweepAngle;
  uniform float uHover;
  uniform float uLevel;
  uniform float uWaveAmp;
  uniform float uWavePhase;
  uniform vec4 uWaves[4]; // radius, strength, width, unused

  void main() {
    float r = length(vPos);
    float angle = atan(vPos.y, vPos.x);
    vec3 colour = vec3(0.0);

    // Core halo: a tight hot point, a small corona and a faint wide falloff. Kept small on
    // purpose: the reference reads as a dark chamber with a single bright dot in it.
    float halo = exp(-r * r * 420.0) * 1.1 + exp(-r * r * 45.0) * 0.2 + exp(-r * r * 5.0) * 0.03;
    colour += mix(uPrimary, uHot, exp(-r * r * 900.0)) * halo * uCore;

    // Faint glass tint inside the reactor.
    float glass = (1.0 - smoothstep(0.55, 0.78, r)) * (0.018 + uLevel * 0.04);
    colour += uSecondary * glass;

    // Energy field under the reactor band, breathing with the radial wave.
    float wave = 1.0 + uWaveAmp * sin(0.89 * 7.0 - uWavePhase);
    float field = exp(-pow((r - 0.89) / 0.075, 2.0));
    colour += uPrimary * field * (0.07 + uLevel * 0.14) * wave;

    // Radar sweep: bright head, exponential trail behind it.
    if (uSweep > 0.001) {
      float behind = mod(uSweepAngle - angle, TAU);
      // Confined to the inner chamber: a radar scope inside the reactor, not a searchlight.
      float band = smoothstep(0.12, 0.16, r) * (1.0 - smoothstep(0.7, 0.75, r));
      float trail = exp(-behind * 3.2) * 0.2;
      float head = exp(-behind * 140.0) * 1.1;
      float rings = 0.82 + 0.18 * sin(r * 140.0);
      colour += uPrimary * band * (trail * rings + head) * uSweep;
    }

    // Shockwaves.
    for (int i = 0; i < 4; i++) {
      vec4 shock = uWaves[i];
      if (shock.y > 0.001) {
        float d = (r - shock.x) / shock.z;
        // Sharp leading edge, soft trailing wake, faded out as it leaves the HUD.
        float ring = (d > 0.0 ? exp(-d * d * 4.0) : exp(-d * d * 0.6)) * shock.y;
        float fade = 1.0 - smoothstep(1.6, 3.4, shock.x);
        colour += mix(uPrimary, uHot, 0.25) * ring * fade;
      }
    }

    // Hover highlight over the reactor ring.
    float hoverBand = exp(-pow((r - 0.89) / 0.09, 2.0));
    colour += uPrimary * hoverBand * uHover * 0.22;

    float energy = max(max(colour.r, colour.g), colour.b);
    gl_FragColor = vec4(colour, clamp(energy, 0.0, 1.0));
  }
`,_m=`
  varying vec3 vNormal;
  varying vec3 vView;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    vNormal = normalize(normalMatrix * normal);
    vView = normalize(-mv.xyz);
    gl_Position = projectionMatrix * mv;
  }
`,Mm=`
  precision highp float;
  uniform vec3 uPrimary;
  uniform vec3 uHot;
  uniform float uCore;
  varying vec3 vNormal;
  varying vec3 vView;
  void main() {
    float facing = clamp(dot(normalize(vNormal), normalize(vView)), 0.0, 1.0);
    float rim = pow(1.0 - facing, 2.0);
    vec3 colour = mix(uHot, uPrimary, rim) * (0.85 + rim * 1.1) * uCore;
    float energy = max(max(colour.r, colour.g), colour.b);
    gl_FragColor = vec4(colour, clamp(energy, 0.0, 1.0));
  }
`;var l3=`
  precision highp float;
  ${Mi}

  uniform vec3 uColor;
  uniform vec3 uPulseColor;
  uniform float uTime;
  uniform float uFlow;      // +1 outward (speaking), -1 inward (listening)
  uniform float uFlowPhase; // integrated on the CPU so speed changes never jump the pulses
  uniform float uPulse;
  uniform float uOpacity;
  uniform float uReveal;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  varying float vDist;
  varying float vSide;
  varying vec4 vTrace;
  varying float vRadius;

  void main() {
    float len = vTrace.x;
    float seed = vTrace.y;
    float boost = vTrace.z;

    // vSide is the world-space offset from the centre line; the ribbon is wider than the line
    // so a one-pixel trace never loses fragments to rasterisation.
    float across = aaBand(abs(vSide), vTrace.w, fwidth(vSide));
    float glow = aaBand(abs(vSide), vTrace.w * 3.0, fwidth(vSide)) * 0.25;

    // Drawn in from the ring outward during boot.
    float reveal = 1.0 - smoothstep(uReveal * (len + 0.2) - 0.2, uReveal * (len + 0.2), vDist);

    float base = 0.24 * smoothstep(0.0, 0.06, vDist);

    // Pulses: a sharp head with an exponential tail behind it.
    float s = uFlow >= 0.0 ? vDist : len - vDist;
    float phase = uFlowPhase * (0.45 + seed * 0.55);
    float period = len + 0.8;
    float head = mod(phase + seed * period, period) - 0.4;
    float d = head - s;
    float pulse = d > 0.0 ? exp(-d * 9.0) : exp(d * 70.0);
    // Second, offset pulse on longer traces.
    float head2 = mod(phase + (seed + 0.5) * period, period) - 0.4;
    float d2 = head2 - s;
    pulse = max(pulse, (d2 > 0.0 ? exp(-d2 * 9.0) : exp(d2 * 70.0)) * step(1.0, len));

    float wave = 1.0 + uWaveAmp * sin(vRadius * 7.0 - uWavePhase);
    float energy = (base * uOpacity * wave * across + pulse * uPulse * (across + glow)) * boost * reveal;
    vec3 colour = mix(uColor, uPulseColor, clamp(pulse * uPulse, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`;var c3=`
  precision highp float;
  ${Mi}
  uniform vec3 uColor;
  uniform float uTime;
  uniform float uOpacity;
  uniform float uReveal;
  varying vec2 vUv;
  varying float vSeed;
  void main() {
    vec2 q = abs(vUv - 0.5) * 2.0;
    float sdf = max(q.x, q.y);
    float px = fwidth(sdf);
    float outline = 1.0 - smoothstep(0.16, 0.16 + px * 1.5, abs(sdf - 0.78));
    float centre = 1.0 - smoothstep(0.28, 0.28 + px * 1.5, sdf);
    // Smooth blink rather than an on/off step: it breathes instead of strobing.
    float blink = 0.55 + 0.45 * smoothstep(-0.4, 0.4, sin(uTime * (1.5 + vSeed * 3.0) + vSeed * 40.0));
    float energy = (outline * 0.55 + centre * blink * 0.7) * uOpacity * uReveal;
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`,Yn=`
  varying vec2 vUv;
  void main() {
    vUv = uv;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,Sm=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uShape; // 0 bracket, 1 square, 2 caret
  uniform float uOpacity;
  uniform float uTime;
  uniform float uLevel;
  varying vec2 vUv;
  void main() {
    vec2 p = vUv - 0.5;
    float energy = 0.0;
    float hot = 0.0;
    if (uShape < 0.5) {
      // Bracket box with a hot centre slot.
      vec2 q = abs(p) * 2.0;
      float box = max(q.x, q.y);
      float px = fwidth(box);
      float outline = 1.0 - smoothstep(0.08, 0.08 + px * 1.5, abs(box - 0.86));
      // Open the long sides in the middle so it reads as brackets, not a box.
      outline *= step(0.42, q.x);
      float slot = (1.0 - smoothstep(0.22, 0.3, q.x)) * (1.0 - smoothstep(0.32, 0.42, q.y));
      energy = outline * 0.9 + slot * (1.6 + uLevel * 2.0);
      hot = slot;
    } else if (uShape < 1.5) {
      vec2 q = abs(p) * 2.0;
      float box = max(q.x, q.y);
      float px = fwidth(box);
      energy = (1.0 - smoothstep(0.8, 0.8 + px * 1.5, box)) * (1.4 + 0.4 * sin(uTime * 3.0));
      hot = 1.0;
    } else {
      // Caret pointing down (+y is outward before rotation).
      float y = p.y + 0.5;
      float halfWidth = y * 0.5;
      float d = abs(p.x) - halfWidth;
      float px = fwidth(d);
      float fill = (1.0 - smoothstep(0.0, px * 1.5, d)) * step(0.0, y) * step(y, 1.0);
      energy = fill * 1.1;
    }
    energy *= uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(hot, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,bm=`
  precision highp float;
  ${Mi}
  uniform vec3 uColor;
  uniform float uPlaneHeight;
  uniform float uLineHalf;
  uniform float uOpacity;
  uniform float uHalfLength;
  uniform float uReveal;
  uniform float uTime;
  varying vec2 vUv;
  void main() {
    float x = abs((vUv.x - 0.5) * 2.0 * uHalfLength);
    float across = abs(vUv.y - 0.5) * uPlaneHeight;
    float line = aaBand(across, uLineHalf, fwidth(across));

    float gapCore = smoothstep(0.09, 0.12, x);
    float inside = 1.0 - smoothstep(0.72, 0.76, x);
    float outside = smoothstep(1.08, 1.14, x) * (1.0 - smoothstep(1.3, uHalfLength, x));
    // Outer dashes march outward, like data leaving the core.
    float f = fract(x * 7.0 - uTime * 0.9);
    float fw = fwidth(x * 7.0);
    float march = smoothstep(0.45 - fw, 0.45, f) * (1.0 - smoothstep(1.0 - fw, 1.0, f));
    float dashes = mix(1.0, march, step(2.1, x));
    float energy = (inside * 0.3 + outside * 0.22 * dashes) * gapCore;
    energy *= line * uOpacity * step(x, uReveal * uHalfLength);
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`,wm=`
  precision highp float;
  ${Mi}
  uniform sampler2D uMap;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uTime;
  varying vec2 vUv;
  void main() {
    vec4 texel = texture2D(uMap, vUv);
    // Red carries body text, green carries highlighted text (drawn hotter).
    float body = texel.r;
    float hot = texel.g;
    // A slow refresh shimmer rather than texel-frequency scanlines (those alias on 1x screens).
    float shimmer = 0.93 + 0.07 * sin(uTime * 2.3 - vUv.y * 5.0);
    float energy = (body * 1.25 + hot * 2.2) * shimmer * uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(hot, 0.0, 1.0) * 0.7);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Tm=`
  attribute vec4 aDust; // radius, angle, z, seed
  attribute float aKind;
  attribute float aStream;
  uniform float uTime;
  uniform float uSpeed;
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uLevel;
  uniform float uDistance;
  uniform float uStreamPhase;
  uniform vec2 uPointer;
  uniform float uPointerAmt;
  varying float vAlpha;
  varying float vKind;
  void main() {
    float seed = aDust.w;
    vec3 p;
    float life = 1.0;
    if (aStream > 0.5) {
      // Spiral current: born on the reactor, carried out along a log spiral (or drawn in when
      // the phase runs backwards while listening), fading at both ends of its path.
      float u = fract(seed * 7.31 + uStreamPhase * (0.35 + seed * 0.65));
      float radius = mix(0.95, 4.8, u);
      float angle = aDust.y + u * 2.4 + uTime * 0.03;
      p = vec3(cos(angle) * radius, sin(angle) * radius, aDust.z * u);
      life = sin(u * 3.14159265);
    } else {
      float radius = aDust.x;
      float angle = aDust.y + uTime * uSpeed * (0.015 + 0.05 / (0.5 + radius));
      radius *= 1.0 + 0.015 * sin(uTime * 0.23 + seed * 31.0);
      p = vec3(cos(angle) * radius, sin(angle) * radius, aDust.z);
    }

    // Gentle turbulence so nothing moves on rails.
    p += 0.07 * vec3(
      sin(uTime * 0.61 + seed * 13.0 + p.y * 1.3),
      cos(uTime * 0.53 + seed * 7.0 + p.x * 1.1),
      sin(uTime * 0.47 + seed * 3.0)
    );

    // Pointer vortex: particles part around the cursor and swirl past it.
    vec2 d = p.xy - uPointer;
    float influence = exp(-dot(d, d) / 0.5) * uPointerAmt;
    vec2 dir = d / max(length(d), 1e-3);
    p.xy += dir * influence * 0.3 + vec2(-dir.y, dir.x) * influence * 0.45;

    // The voice pushes the dust off the reactor rim.
    float rr = length(p.xy);
    p.xy *= 1.0 + uLevel * 0.09 * exp(-pow(rr - 1.0, 2.0) * 3.0);

    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * mv;
    float twinkle = 0.5 + 0.5 * sin(uTime * (0.8 + seed * 3.2) + seed * 60.0);
    float size = uSize * (0.45 + seed * 1.3) * (1.0 + aKind * 0.4) * (1.0 + influence * 0.8);
    gl_PointSize = size * uPixelRatio * (uDistance / max(-mv.z, 0.1));
    float fadeNear = smoothstep(0.3, 1.2, length(p.xy));
    vAlpha = (0.18 + 0.82 * twinkle * twinkle) * (0.5 + uLevel * 0.9 + influence * 1.4) * fadeNear * life;
    vKind = aKind;
  }
`,Em=`
  attribute vec4 aDust; // x, y, z, seed
  attribute float aKind;
  uniform float uTime;
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uLevel;
  uniform float uDistance;
  varying float vAlpha;
  varying float vKind;
  void main() {
    vec3 p = aDust.xyz;
    p.x += sin(uTime * 0.07 + aDust.w * 20.0) * 0.18;
    p.y += sin(uTime * 0.05 + aDust.w * 11.0) * 0.1;
    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_Position = projectionMatrix * mv;
    gl_PointSize = uSize * (0.35 + aDust.w * 0.65) * uPixelRatio * (uDistance / max(-mv.z, 0.1));
    float breathe = 0.65 + 0.35 * sin(uTime * (0.3 + aDust.w * 0.5) + aDust.w * 9.0);
    vAlpha = (0.02 + aDust.w * 0.045) * breathe * (1.0 + uLevel * 0.6);
    vKind = aKind;
  }
`,Am=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uAlert;
  uniform float uOpacity;
  varying float vAlpha;
  varying float vKind;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    float core = 1.0 - smoothstep(0.0, 0.5, d);
    core *= core;
    float energy = core * vAlpha * uOpacity;
    vec3 colour = mix(uColor, uAlert, vKind);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Cm=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uAlert;
  uniform float uOpacity;
  varying float vAlpha;
  varying float vKind;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    // Lens bokeh: flat disc with a slightly brighter rim.
    float disc = 1.0 - smoothstep(0.44, 0.5, d);
    float rim = smoothstep(0.3, 0.47, d) * 0.5 + 0.5;
    float energy = disc * rim * vAlpha * uOpacity;
    vec3 colour = mix(uColor, uAlert, vKind);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Rm=`
  attribute float aLife; // 1 at birth -> 0 at death
  uniform float uSize;
  uniform float uPixelRatio;
  uniform float uDistance;
  varying float vLife;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    gl_Position = projectionMatrix * mv;
    gl_PointSize = aLife > 0.0 ? uSize * (0.5 + aLife) * uPixelRatio * (uDistance / max(-mv.z, 0.1)) : 0.0;
    vLife = aLife;
  }
`,Pm=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uHot;
  varying float vLife;
  void main() {
    if (vLife <= 0.0) discard;
    float d = length(gl_PointCoord - 0.5);
    float core = 1.0 - smoothstep(0.0, 0.5, d);
    float energy = core * core * vLife * 2.2;
    vec3 colour = mix(uColor, uHot, vLife);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Im=`
  precision highp float;
  ${Mi}
  uniform sampler2D uMap;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uTime;
  uniform float uAspect; // width / height
  uniform float uHover;
  uniform float uFlash;
  uniform float uReveal;
  uniform float uSeed;
  varying vec2 vUv;
  void main() {
    vec4 texel = texture2D(uMap, vUv);
    float body = texel.r;
    float hot = texel.g;

    // Distance to the nearest edge, in units of panel height, so the frame has the same
    // weight on a wide panel as on a slim one.
    vec2 d = (0.5 - abs(vUv - 0.5)) * vec2(uAspect, 1.0);
    float edge = min(d.x, d.y);
    float px = fwidth(edge);
    float inset = 0.03;
    float border = aaBand(abs(edge - inset), 0.0028, px);
    // Corner brackets: the frame thickens where both edges are close, and reaches further
    // along the sides while the pointer is over the panel.
    float reach = inset + 0.15 + uHover * 0.1;
    float corner = 1.0 - step(reach, max(d.x, d.y));
    float bracket = aaBand(abs(edge - inset), 0.009, px) * corner;
    float inside = smoothstep(inset - px, inset + px, edge);

    // Boot: the panel opens from its centre line.
    float wipe = 1.0 - smoothstep(uReveal, uReveal + 0.02, abs(vUv.y - 0.5) * 2.0);

    float glass = (0.022 + uHover * 0.045) * (0.55 + 0.45 * vUv.y);
    // One slow refresh band per panel, far wider than a pixel.
    float scan = exp(-pow((fract(vUv.y * 0.7 - uTime * 0.11 + uSeed) - 0.5) * 16.0, 2.0)) * (0.04 + uHover * 0.05);
    float shimmer = 0.93 + 0.07 * sin(uTime * 2.3 - vUv.y * 5.0 + uSeed * 6.0);

    float text = (body * 1.2 + hot * 2.2) * shimmer;
    float frame = border * 0.42 + bracket * (1.0 + uHover * 0.9);
    float energy = (text + glass + scan) * inside + frame;
    energy *= (1.0 + uFlash * 1.4 + uHover * 0.25) * uOpacity * wipe;
    vec3 colour = mix(uColor, uHot, clamp(hot * 0.7 + bracket * 0.35 + uFlash * 0.3, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Dm=`
  varying vec2 vPlane;
  void main() {
    vPlane = position.xy;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,Lm=`
  precision highp float;
  ${Mi}
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uLevel;
  uniform float uWavePhase;
  uniform vec2 uExtent; // half-size of the plane
  uniform vec2 uCentre; // point of the plane directly under the reactor
  uniform float uPointerX;
  uniform float uPointerAmt;
  uniform vec4 uWaves[4]; // radius, strength, width, unused
  varying vec2 vPlane;

  // Anti-aliased grid lines. A cell that shrinks toward a few pixels dissolves instead of
  // aliasing into moir\xE9, which is what happens to every grid at its horizon.
  float gridLines(vec2 p, float density) {
    vec2 g = p * density;
    vec2 w = max(fwidth(g), vec2(1e-5));
    vec2 a = abs(fract(g - 0.5) - 0.5) / w;
    float line = 1.0 - min(min(a.x, a.y), 1.0);
    return line * (1.0 - smoothstep(0.18, 0.5, max(w.x, w.y)));
  }

  void main() {
    vec2 rel = vPlane - uCentre;
    float r = length(rel);
    float minor = gridLines(vPlane, 4.0);
    float major = gridLines(vPlane, 1.0);

    // No hard border: the plane fades toward its far edge and its sides.
    vec2 e = abs(vPlane) / uExtent;
    float fade = (1.0 - smoothstep(0.45, 1.0, e.x)) * (1.0 - smoothstep(0.35, 1.0, e.y));

    // The shared radial wave rolls outward along the floor, and each syllable's shockwave
    // continues from the reactor onto it.
    float roll = exp(-pow((fract(r * 0.33 - uWavePhase * 0.07) - 0.5) * 6.0, 2.0));
    float shock = 0.0;
    for (int i = 0; i < 4; i++) {
      vec4 wave = uWaves[i];
      shock += wave.y * exp(-pow((r - wave.x * 1.5) / (wave.z * 5.0 + 0.1), 2.0));
    }
    float pointer = uPointerAmt * exp(-pow((vPlane.x - uPointerX) * 1.3, 2.0));

    float lines = minor * 0.2 + major * 0.5;
    float energy = lines * (0.3 + roll * (0.45 + uLevel * 2.2) + shock * 2.4 + pointer * 0.55);
    // Pool of light where the reactor's projection lands.
    energy += exp(-r * r * 0.7) * (0.03 + uLevel * 0.12);
    energy *= fade * uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(shock + roll * uLevel * 1.5, 0.0, 1.0) * 0.6);
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,Um=`
  uniform float uSwell;
  varying float vFacing;
  void main() {
    // Edges of a solid centred on the origin: the vertex direction is its own normal.
    vFacing = normalize(normalMatrix * normalize(position)).z;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position * (1.0 + uSwell), 1.0);
  }
`,Nm=`
  precision highp float;
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uHeat;
  varying float vFacing;
  void main() {
    // Edges on the far side dim, so the wireframe reads as a solid turning in space rather
    // than as a flat tangle of lines.
    float facing = 0.22 + 0.78 * smoothstep(-0.5, 0.7, vFacing);
    float energy = uOpacity * facing;
    gl_FragColor = vec4(mix(uColor, uHot, clamp(uHeat, 0.0, 1.0)) * energy, clamp(energy, 0.0, 1.0));
  }
`,Fm=`
  precision highp float;
  ${Mi}
  uniform vec3 uColor;
  uniform vec3 uHot;
  uniform float uOpacity;
  uniform float uTime;
  uniform float uPress;
  uniform float uPing; // 1 at the click, decays to 0
  uniform float uOver; // over something interactive
  varying vec2 vUv;
  void main() {
    vec2 p = (vUv - 0.5) * 2.0;
    float r = length(p);
    float angle = atan(p.y, p.x);
    float px = fwidth(r);

    float ringRadius = mix(0.3, 0.2, uPress) + uOver * 0.09;
    float ring = aaBand(abs(r - ringRadius), 0.011, px);
    // Three arcs orbiting the ring; they close up while a button is held.
    float turn = fract((angle + uTime * (1.2 + uOver * 2.0)) / TAU * 3.0);
    float arcs = aaBand(abs(r - (ringRadius + 0.11)), 0.009, px) * step(mix(0.55, 0.15, uPress), turn);
    // Four axis ticks.
    float off = abs(fract(angle / TAU * 4.0 + 0.5) - 0.5) * (TAU / 4.0) * r;
    float ticks = aaBand(off, 0.009, fwidth(off)) * step(ringRadius + 0.19, r) * step(r, ringRadius + 0.3);
    float dotCore = 1.0 - smoothstep(0.03, 0.03 + px * 1.5, r);
    // Click ping: a ring that expands to the edge of the quad and fades.
    float ping = aaBand(abs(r - (1.0 - uPing) * 0.94), 0.006 + 0.03 * uPing, px) * uPing * step(0.001, uPing);

    float energy = (ring * 0.85 + arcs * 0.65 + ticks * 0.55 + dotCore * 1.5 + ping * 1.8) * uOpacity;
    vec3 colour = mix(uColor, uHot, clamp(dotCore + ping + uPress * 0.5 + uOver * 0.3, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`,km=`
  varying vec2 vUv;
  void main() {
    vUv = uv;
    // Clip-space quad at the far plane: ignores the camera entirely.
    gl_Position = vec4(position.xy * 2.0, 0.9999, 1.0);
  }
`,zm=`
  precision highp float;
  ${Mi}
  uniform vec3 uBase;
  uniform vec3 uGlow;
  uniform vec3 uSecondary;
  uniform vec2 uResolution;
  uniform vec2 uCenter; // HUD centre in UV
  uniform float uTime;
  uniform float uLevel;
  varying vec2 vUv;
  void main() {
    vec2 aspect = vec2(uResolution.x / max(uResolution.y, 1.0), 1.0);
    vec2 p = (vUv - uCenter) * aspect;
    float r = length(p);
    vec3 colour = uBase;
    colour += uGlow * (exp(-r * r * 1.4) * 0.4 + exp(-r * r * 7.0) * 0.1) * (1.0 + uLevel * 0.35);
    colour += uGlow * 0.3 * exp(-pow((vUv.y - 0.12) * 4.0, 2.0)); // low horizon haze
    // Edge falloff.
    colour *= mix(0.55, 1.0, 1.0 - smoothstep(0.25, 1.25, r));
    // Ordered dither (sub-LSB) so the dark gradient never bands into visible steps.
    colour += (hash21(gl_FragCoord.xy) - 0.5) / 255.0;
    gl_FragColor = vec4(colour, 1.0);
  }
`,Om={uniforms:{tDiffuse:{value:null},uTime:{value:0},uResolution:{value:new oe(1,1)},uAberration:{value:4e-4},uGrain:{value:0},uVignette:{value:.35},uGlitch:{value:0},uFlicker:{value:1},uAlert:{value:new L(1,.24,.43)},uAlertMix:{value:0}},vertexShader:`
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
    }
  `,fragmentShader:`
    precision highp float;
    ${Mi}
    uniform sampler2D tDiffuse;
    uniform float uTime;
    uniform vec2 uResolution;
    uniform float uAberration;
    uniform float uGrain;
    uniform float uVignette;
    uniform float uGlitch;
    uniform float uFlicker;
    uniform vec3 uAlert;
    uniform float uAlertMix;
    varying vec2 vUv;

    void main() {
      vec2 uv = vUv;

      // Glitch: displace a few horizontal slices sideways for a handful of frames.
      if (uGlitch > 0.001) {
        float slice = floor(uv.y * 28.0) + floor(uTime * 24.0) * 7.0;
        float pick = hash11(slice);
        if (pick < uGlitch * 0.4) {
          uv.x += (hash11(slice + 3.1) - 0.5) * 0.07 * uGlitch;
        }
      }

      vec2 centred = uv - 0.5;
      float dist = length(centred);
      vec4 base = texture2D(tDiffuse, uv);
      vec3 colour = base.rgb;
      // Chromatic aberration only toward the edges and on glitches: the centre stays sharp.
      if (uAberration > 0.00001) {
        vec2 shift = centred * uAberration * dist * 2.4 * (1.0 + uGlitch * 6.0);
        colour.r = texture2D(tDiffuse, uv + shift).r;
        colour.b = texture2D(tDiffuse, uv - shift).b;
      }

      // Slow rolling refresh band, far wider than a pixel.
      float roll = exp(-pow((fract(uv.y - uTime * 0.05) - 0.5) * 18.0, 2.0));
      colour *= 1.0 + roll * 0.035;

      if (uGrain > 0.0) colour += (hash21(uv * uResolution + fract(uTime) * 100.0) - 0.5) * uGrain;
      colour *= mix(1.0, 1.0 - smoothstep(0.3, 0.95, dist), uVignette);
      colour *= uFlicker;
      // Alert tint: the whole interface leans toward the alert colour, keeping its luminance
      // structure, for the moment an error or warning is signalled.
      float luma = dot(colour, vec3(0.299, 0.587, 0.114));
      colour = mix(colour, uAlert * luma * 1.7, uAlertMix);

      gl_FragColor = vec4(max(colour, 0.0), base.a);
    }
  `};var ml='"Rajdhani", "Orbitron", "Segoe UI", "Roboto", "Helvetica Neue", Arial, sans-serif',si='"Share Tech Mono", "Roboto Mono", Consolas, "Courier New", monospace',FS="ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#%&*+<>/\\",Mh=1024,Ii="rgb(255,0,0)",Si="rgb(120,0,0)",Zn="rgb(70,0,0)",ri="rgb(0,255,0)",Sh=class{mesh;material;canvas;context;texture;lastKey="";placement;constructor(i,e){this.placement=i,this.canvas=document.createElement("canvas");let t=this.canvas.getContext("2d");if(!t)throw new Error("2D canvas unavailable for Jarvis labels");this.context=t,this.texture=new fn(this.canvas),this.texture.colorSpace=fi,this.texture.minFilter=di,this.texture.magFilter=_t,this.texture.anisotropy=4,this.material=new ve({uniforms:{uMap:new W(this.texture),uColor:e.uColor,uHot:e.uHot,uTime:e.uTime,uOpacity:new W(1)},vertexShader:Yn,fragmentShader:wm,transparent:!0,depthWrite:!1,depthTest:!1,blending:Lt,premultipliedAlpha:!0}),this.mesh=new Xe(new Tt(1,1),this.material),this.mesh.renderOrder=6,this.applyPlacement(i)}get align(){return this.placement.align}applyPlacement(i){this.placement=i,this.mesh.position.set(i.x,i.y,.35),this.mesh.scale.set(i.width,i.height,1);let e=Math.round(Mh*i.height/i.width);(this.canvas.width!==Mh||this.canvas.height!==e)&&(this.canvas.width=Mh,this.canvas.height=e,this.texture.dispose(),this.lastKey="")}invalidate(){this.lastKey=""}update(i,e){if(i===this.lastKey)return;this.lastKey=i;let{width:t,height:n}=this.canvas;this.context.setTransform(1,0,0,1,0,0),this.context.fillStyle="#000",this.context.fillRect(0,0,t,n),e(this.context,t,n),this.texture.needsUpdate=!0}dispose(){this.texture.dispose(),this.material.dispose(),this.mesh.geometry.dispose()}},Bm=class{target="";startedAt=0;set(i,e){i!==this.target&&(this.target=i,this.startedAt=e)}read(i){let e=i-this.startedAt,t=Math.floor(i*30),n="";for(let s=0;s<this.target.length;s++){let r=this.target[s],o=.1+s*.035;if(r===" "||e>=o)n+=r;else{let a=Math.abs(Math.sin((s+1)*12.9898+t*78.233))*43758.5453;n+=FS[Math.floor((a-Math.floor(a))*45)]}}return n}};function zt(i,e,t,n,s){i.font=`${e} ${t}px ${n}`,i.letterSpacing=`${s}px`}function kS(i,e,t){return i==="left"?t:i==="right"?e-t:e/2}function Hm(i,e,t,n,s){let r=kS(n,e,18);i.textAlign=n,i.textBaseline="alphabetic";let o=s.title.slice(0,Math.ceil(s.title.length*s.reveal));zt(i,600,78,ml,16),i.fillStyle=Ii,i.fillText(o,r,t*.36);let a=t*.47,l=e*.82*s.reveal,c=n==="right"?r-l:n==="left"?r:r-l/2;i.fillStyle=Si,i.fillRect(c,a,l,3),i.fillStyle=ri;let h=n==="right"?r-46:n==="left"?r:r-23;i.fillRect(h,a-4,46,11),zt(i,600,40,ml,10),i.fillStyle=ri,i.fillText(s.state,r,t*.7),zt(i,500,24,si,6),i.fillStyle=Si,i.fillText(s.subtitle,r,t*.9)}function bh(i){let e=Math.max(0,Math.floor(i));return[Math.floor(e/3600),Math.floor(e%3600/60),e%60].map(t=>String(t).padStart(2,"0")).join(":")}function Vm(i){let e="";for(let t=0;t<i.bars.length;t++)e+=Math.round((i.bars[t]??0)*12).toString(16);return`${i.active?Math.round(i.db):"x"}|${i.active?Math.round(i.hz/2):"x"}|${Math.floor(i.uptimeSeconds)}|${e}`}function Gm(i,e,t,n,s){let o=[["VOX",s.active?`${s.db.toFixed(1)} dB`:"--.- dB"],["PITCH",s.active&&s.hz>0?`${String(Math.round(s.hz)).padStart(4,"0")} Hz`:"---- Hz"],["UPTIME",bh(s.uptimeSeconds)]],a=Math.min(e-36,600),l=n==="left"?18:n==="right"?e-18-a:(e-a)/2,c=t*.2;o.forEach(([d,u],f)=>{let g=t*.2+f*c;i.textAlign="left",zt(i,500,42,si,6),i.fillStyle=Si,i.fillText(d,l,g),i.textAlign="right",zt(i,600,48,si,4),i.fillStyle=f===0&&s.active?ri:Ii,i.fillText(u,l+a,g),i.fillStyle=Zn,i.fillRect(l,g+12,a,2)});let h=s.bars.length;if(h>0){let d=t*.7,u=t*.95,f=6,g=(a-f*(h-1))/h;for(let x=0;x<h;x++){let m=Math.max(.04,Math.min(1,s.bars[x]??0)),p=(u-d)*m;i.fillStyle=m>.7?ri:Ii,i.fillRect(l+x*(g+f),u-p,g,p)}}}var wh=768,It=38,zS=66;function Wm(i,e){return i==="wide"?[{id:"chrono",x:-2.24,y:1.2,z:-.22,width:1,height:.38,yaw:.42,pitch:.16,opacity:.8,bootDelay:1.5},{id:"log",x:-2.26,y:-.36,z:.34,width:1.06,height:.62,yaw:.42,pitch:0,opacity:1,bootDelay:1.35},{id:"tracking",x:-2.24,y:-1.3,z:-.22,width:1,height:.36,yaw:.42,pitch:-.16,opacity:.8,bootDelay:1.65},{id:"systems",x:2.24,y:1.27,z:-.22,width:1,height:.42,yaw:-.42,pitch:.16,opacity:.8,bootDelay:1.55},{id:"spectrum",x:2.26,y:.36,z:.34,width:1.06,height:.62,yaw:-.42,pitch:0,opacity:1,bootDelay:1.4},{id:"waveform",x:2.24,y:-1.24,z:-.22,width:1,height:.4,yaw:-.42,pitch:-.16,opacity:.8,bootDelay:1.7}]:e<3.05?[]:[{id:"spectrum",x:0,y:2.62,z:.2,width:1.5,height:.56,yaw:0,pitch:.2,opacity:.95,bootDelay:1.4},{id:"log",x:0,y:-2.68,z:.2,width:1.5,height:.56,yaw:0,pitch:-.2,opacity:.95,bootDelay:1.5}]}function Th(i,e,t,n){return i+(e-i)*(1-Math.exp(-t*n))}var Xm=class{id;mesh;material;hover=0;focus=0;flash=0;placement;canvas;context;texture;seed;lastKey="";constructor(i,e){this.id=i.id,this.placement=i,this.seed=(i.x*.37+i.y*.61+7)%1,this.canvas=document.createElement("canvas");let t=this.canvas.getContext("2d");if(!t)throw new Error("2D canvas unavailable for Jarvis panels");this.context=t,this.texture=new fn(this.canvas),this.texture.colorSpace=fi,this.texture.minFilter=di,this.texture.magFilter=_t,this.texture.anisotropy=4,this.material=new ve({uniforms:{uMap:new W(this.texture),uColor:e.uColor,uHot:e.uHot,uTime:e.uTime,uOpacity:new W(0),uAspect:new W(i.width/i.height),uHover:new W(0),uFlash:new W(0),uReveal:new W(0),uSeed:new W(this.seed)},vertexShader:Yn,fragmentShader:Im,side:Wt,transparent:!0,depthWrite:!1,depthTest:!1,blending:Lt,premultipliedAlpha:!0}),this.mesh=new Xe(new Tt(1,1),this.material),this.mesh.renderOrder=6,this.applyPlacement(i)}applyPlacement(i){this.placement=i,this.material.uniforms.uAspect.value=i.width/i.height;let e=Math.round(wh*i.height/i.width);(this.canvas.width!==wh||this.canvas.height!==e)&&(this.canvas.width=wh,this.canvas.height=e,this.texture.dispose(),this.lastKey="")}invalidate(){this.lastKey=""}draw(i,e){if(i===this.lastKey)return;this.lastKey=i;let{width:t,height:n}=this.canvas;this.context.setTransform(1,0,0,1,0,0),this.context.fillStyle="#000",this.context.fillRect(0,0,t,n),e(this.context,t,n),this.texture.needsUpdate=!0}update(i,e){this.hover=Th(this.hover,e.hovered?1:0,10,i),this.focus=Th(this.focus,e.focused?1:0,7,i),this.flash*=Math.exp(-i*2.6);let t=this.placement,n=this.focus*.22,s=this.hover*.14+this.focus*.5,r=Math.sin(e.time*.6+this.seed*6.28)*.012;this.mesh.position.set(t.x*(1-n),t.y*(1-n)+r,t.z*e.depth+s);let o=1+this.hover*.05+this.focus*.25;this.mesh.scale.set(t.width*o,t.height*o,1);let a=1-this.focus*.75;this.mesh.rotation.set(t.pitch*a*Math.min(1,e.depth)+Math.sin(e.time*.4+this.seed*3)*.012,t.yaw*a*Math.min(1,e.depth),0);let l=Math.max(0,Math.min(1,(e.time-t.bootDelay)/.7)),c=this.material.uniforms;c.uReveal.value=1-Math.pow(1-l,3),c.uHover.value=Math.min(1,this.hover+this.focus*.7),c.uFlash.value=this.flash;let h=e.dimmed?.4:1,d=c.uOpacity.value;c.uOpacity.value=Th(d,t.opacity*h*e.gain*(l>0?1:0),8,i)}dispose(){this.texture.dispose(),this.material.dispose(),this.mesh.geometry.dispose()}};function rr(i,e,t,n,s=!1){return i.textBaseline="alphabetic",i.textAlign="left",zt(i,600,30,ml,6),i.fillStyle=Ii,i.fillText(t,It,52),i.textAlign="right",zt(i,500,22,si,2),i.fillStyle=s?ri:Si,i.fillText(n,e-It,50),i.fillStyle=Zn,i.fillRect(It,zS,e-76,2),i.fillStyle=ri,i.fillRect(It,63,44,8),84}function qm(i){let e=i.active?`${Math.round(i.db)}|${Math.round(i.hz/4)}|`:"x|";for(let t=0;t<i.bars.length;t++)e+=Math.round((i.bars[t]??0)*24).toString(36),e+=Math.round((i.peaks[t]??0)*24).toString(36);return e}function Ym(i,e,t,n){let s=rr(i,e,"VOICE SPECTRUM",n.active?`${n.db.toFixed(1)} dB`:"NO SIGNAL",n.active)+6,r=t-58,o=It,a=e-It,l=n.bars.length,c=5,h=(a-o-c*(l-1))/l;i.fillStyle=Zn;for(let d of[.25,.5,.75,1])i.fillRect(o,Math.round(r-(r-s)*d),a-o,1);for(let d=0;d<l;d++){let u=Math.max(.02,Math.min(1,n.bars[d]??0)),f=o+d*(h+c),g=(r-s)*u;i.fillStyle=u>.72?ri:Ii,i.fillRect(f,r-g,h,g);let x=Math.min(1,n.peaks[d]??0);x>u+.02&&(i.fillStyle=ri,i.fillRect(f,r-(r-s)*x-3,h,3))}i.fillStyle=Si,i.fillRect(o,r+4,a-o,2),zt(i,500,20,si,2),i.textAlign="left",i.fillText("LF",o,t-24),i.textAlign="right",i.fillText("HF",a,t-24),i.textAlign="center",i.fillStyle=n.active&&n.hz>0?Ii:Si,i.fillText(n.active&&n.hz>0?`PEAK ${Math.round(n.hz)} Hz`:"PEAK ---- Hz",e/2,t-24)}function Zm(i,e,t,n){let s=rr(i,e,"WAVEFORM",n.active?"LIVE":"IDLE",n.active),r=t-30,o=(s+r)/2,a=(r-s)/2,l=It,c=e-It;i.fillStyle=Zn,i.fillRect(l,Math.round(o),c-l,1);for(let g=0;g<=8;g++){let x=Math.round(l+(c-l)*g/8);i.fillRect(x,o-(g%4===0?14:7),1,g%4===0?28:14)}let h=[],d=n.spectrum.length;for(let g=0;g<6;g++){let x=Math.floor(g/6*d),m=Math.floor((g+1)/6*d),p=0;for(let y=x;y<m;y++)p=Math.max(p,n.spectrum[y]??0);h.push([p,1.5+g*2.1])}let u=n.active?.3+n.level*.7:.015;i.beginPath();let f=160;for(let g=0;g<=f;g++){let x=g/f,m=0;for(let _=0;_<h.length;_++){let[T,w]=h[_];m+=T*Math.sin(x*w*Math.PI*2+n.time*(3+_*1.7)+_)}let p=.5-.5*Math.cos(x*Math.PI*2),y=o-Math.max(-1,Math.min(1,m/2.4*u*p))*a,E=l+(c-l)*x;g===0?i.moveTo(E,y):i.lineTo(E,y)}i.lineWidth=3,i.lineJoin="round",i.strokeStyle=n.active&&n.level>.45?ri:Ii,i.stroke()}function Km(i,e,t,n){let s=rr(i,e,"SYSTEMS",`${n.filter(c=>c.hot).length}/${n.length} ACTIVE`),r=t-s-18,o=Math.max(1,Math.floor(r/46)),a=n.slice(0,o),l=r/Math.max(a.length,1);a.forEach((c,h)=>{let d=s+l*(h+.5)+10;i.fillStyle=c.hot?ri:Si,i.fillRect(It,d-20,12,12),i.textAlign="left",zt(i,500,26,si,3),i.fillStyle=Si,i.fillText(c.label,66,d-8),i.textAlign="right",zt(i,600,28,si,2),i.fillStyle=c.hot?ri:Ii,i.fillText(c.value,e-It,d-8)})}function Eh(i,e){return i?Math.min(i.text.length,Math.floor((e-i.bornAt)*70)):0}function jm(i,e,t,n,s){let r=rr(i,e,"EVENT LOG",`${String(n.length?n[n.length-1].id:0).padStart(4,"0")}`),o=42,a=Math.max(1,Math.floor((t-r-14)/o)),l=n.slice(-a),c=l[l.length-1];l.forEach((h,d)=>{let u=r+o*(d+1)-12,f=h===c;i.textAlign="left",zt(i,500,22,si,1),i.fillStyle=Zn,i.fillText(h.stamp,It,u),zt(i,f?600:500,25,si,1),i.fillStyle=f?ri:d>=l.length-3?Ii:Si;let g=h.text;if(f){let x=Eh(h,s);g=h.text.slice(0,x)+(x<h.text.length?"\u2588":"")}i.fillText(OS(i,g,e-76-132),170,u)}),l.length===0&&(zt(i,500,24,si,2),i.fillStyle=Si,i.textAlign="left",i.fillText("AWAITING EVENTS",It,r+34))}function OS(i,e,t){if(i.measureText(e).width<=t)return e;let n=e;for(;n.length>1&&i.measureText(`${n}\u2026`).width>t;)n=n.slice(0,-1);return`${n}\u2026`}function $m(i){let e=(t,n)=>Math.round(t/n);return`${i.active?`${e(i.x,.02)}|${e(i.y,.02)}`:"x"}|${e(i.yaw,.01)}|${e(i.pitch,.01)}|${e(i.zoom,.01)}`}function gl(i,e){return`${i<0?"-":"+"}${Math.abs(i).toFixed(e)}`}function Jm(i,e,t,n){let s=rr(i,e,"TRACKING",n.active?"TARGET LOCK":"NO TARGET",n.active),r=t-s-22,o=It+r/2,a=s+r/2;if(i.strokeStyle=Si,i.lineWidth=2,i.strokeRect(It,s,r,r),i.fillStyle=Zn,i.fillRect(It,Math.round(a),r,1),i.fillRect(Math.round(o),s,1,r),i.beginPath(),i.arc(o,a,r*.3,0,Math.PI*2),i.strokeStyle=Zn,i.stroke(),n.active){let u=o+Math.max(-3,Math.min(3,n.x))/3*(r/2-6),f=a-Math.max(-3,Math.min(3,n.y))/3*(r/2-6);i.fillStyle=ri,i.fillRect(u-5,f-5,10,10),i.fillStyle=Ii,i.fillRect(u-16,Math.round(f),32,1),i.fillRect(Math.round(u),f-16,1,32)}let l=It+r+34,c=[["POS",n.active?`${gl(n.x,2)} ${gl(n.y,2)}`:"--.-- --.--"],["ATT",`${gl(n.yaw*180/Math.PI,0)}\xB0 ${gl(n.pitch*180/Math.PI,0)}\xB0`],["ZOOM",`${n.zoom.toFixed(2)}x`]],h=r/c.length;c.forEach(([d,u],f)=>{let g=s+h*(f+.5)+9;i.textAlign="left",zt(i,500,24,si,3),i.fillStyle=Si,i.fillText(d,l,g),i.textAlign="right",zt(i,600,27,si,1),i.fillStyle=f===0&&n.active?ri:Ii,i.fillText(u,e-It,g)})}var BS=["SUN","MON","TUE","WED","THU","FRI","SAT"],HS=["JAN","FEB","MAR","APR","MAY","JUN","JUL","AUG","SEP","OCT","NOV","DEC"];function Ah(i){return[i.getHours(),i.getMinutes(),i.getSeconds()].map(e=>String(e).padStart(2,"0")).join(":")}function Qm(i,e,t,n,s){let r=rr(i,e,"CHRONO",`${BS[n.getDay()]} ${String(n.getDate()).padStart(2,"0")} ${HS[n.getMonth()]} ${n.getFullYear()}`),o=r+(t-r)*.62;i.textAlign="left",zt(i,600,92,si,4),i.fillStyle=ri,i.fillText(Ah(n),It,o),i.textAlign="right",zt(i,500,22,si,3),i.fillStyle=Si,i.fillText("SESSION",e-It,o-42),zt(i,600,30,si,2),i.fillStyle=Ii,i.fillText(bh(s),e-It,o)}var ro={name:"OutputShader",uniforms:{tDiffuse:{value:null},toneMappingExposure:{value:1}},vertexShader:`
		precision highp float;

		uniform mat4 modelViewMatrix;
		uniform mat4 projectionMatrix;

		attribute vec3 position;
		attribute vec2 uv;

		varying vec2 vUv;

		void main() {

			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		precision highp float;

		uniform sampler2D tDiffuse;

		#include <tonemapping_pars_fragment>
		#include <colorspace_pars_fragment>

		varying vec2 vUv;

		void main() {

			gl_FragColor = texture2D( tDiffuse, vUv );

			// tone mapping

			#ifdef LINEAR_TONE_MAPPING

				gl_FragColor.rgb = LinearToneMapping( gl_FragColor.rgb );

			#elif defined( REINHARD_TONE_MAPPING )

				gl_FragColor.rgb = ReinhardToneMapping( gl_FragColor.rgb );

			#elif defined( CINEON_TONE_MAPPING )

				gl_FragColor.rgb = CineonToneMapping( gl_FragColor.rgb );

			#elif defined( ACES_FILMIC_TONE_MAPPING )

				gl_FragColor.rgb = ACESFilmicToneMapping( gl_FragColor.rgb );

			#elif defined( AGX_TONE_MAPPING )

				gl_FragColor.rgb = AgXToneMapping( gl_FragColor.rgb );

			#elif defined( NEUTRAL_TONE_MAPPING )

				gl_FragColor.rgb = NeutralToneMapping( gl_FragColor.rgb );

			#elif defined( CUSTOM_TONE_MAPPING )

				gl_FragColor.rgb = CustomToneMapping( gl_FragColor.rgb );

			#endif

			// color space

			#ifdef SRGB_TRANSFER

				gl_FragColor = sRGBTransferOETF( gl_FragColor );

			#endif

		}`};var vl=class extends Pi{constructor(){super(),this.isOutputPass=!0,this.uniforms=xn.clone(ro.uniforms),this.material=new Hs({name:ro.name,uniforms:this.uniforms,vertexShader:ro.vertexShader,fragmentShader:ro.fragmentShader}),this._fsQuad=new Gn(this.material),this._outputColorSpace=null,this._toneMapping=null}render(e,t,n){this.uniforms.tDiffuse.value=n.texture,this.uniforms.toneMappingExposure.value=e.toneMappingExposure,(this._outputColorSpace!==e.outputColorSpace||this._toneMapping!==e.toneMapping)&&(this._outputColorSpace=e.outputColorSpace,this._toneMapping=e.toneMapping,this.material.defines={},Ye.getTransfer(this._outputColorSpace)===st&&(this.material.defines.SRGB_TRANSFER=""),this._toneMapping===zr?this.material.defines.LINEAR_TONE_MAPPING="":this._toneMapping===Or?this.material.defines.REINHARD_TONE_MAPPING="":this._toneMapping===Br?this.material.defines.CINEON_TONE_MAPPING="":this._toneMapping===gn?this.material.defines.ACES_FILMIC_TONE_MAPPING="":this._toneMapping===Vr?this.material.defines.AGX_TONE_MAPPING="":this._toneMapping===Gr?this.material.defines.NEUTRAL_TONE_MAPPING="":this._toneMapping===Hr&&(this.material.defines.CUSTOM_TONE_MAPPING=""),this.material.needsUpdate=!0),this.renderToScreen===!0?(e.setRenderTarget(null),this._fsQuad.render(e)):(e.setRenderTarget(t),this.clear&&e.clear(e.autoClearColor,e.autoClearDepth,e.autoClearStencil),this._fsQuad.render(e))}dispose(){this.material.dispose(),this._fsQuad.dispose()}};var VS=35,or=8,Ji=64,Ch=20,eg=4,fs=-.38,GS=.35,xl=32,WS=-1.82,tg=-2.2,XS=8,ig=5.6,qS=2.4,YS=24,ng={idle:{spin:1,glow:.55,sweep:0,chase:0,flow:.35,focus:1,core:.25,meter:.1,dust:.6},listening:{spin:.55,glow:.8,sweep:1,chase:0,flow:-1,focus:.962,core:.45,meter:.18,dust:.45},thinking:{spin:3.2,glow:.92,sweep:0,chase:1,flow:.6,focus:1,core:1,meter:0,dust:1.6},speaking:{spin:1.35,glow:.75,sweep:0,chase:0,flow:1,focus:1.015,core:.35,meter:0,dust:1.1}},sg={idle:"STANDBY",listening:"LISTENING",thinking:"PROCESSING",speaking:"RESPONDING"},rg={info:{wave:.22,sparks:6,glitch:.08,flash:.15,burst:.5,alert:0,label:"NOTICE"},message:{wave:.3,sparks:10,glitch:.1,flash:.25,burst:.8,alert:0,label:"MESSAGE RECEIVED"},tool:{wave:.36,sparks:14,glitch:.18,flash:.2,burst:1,alert:0,label:"TOOL CALL"},success:{wave:.6,sparks:26,glitch:.1,flash:.8,burst:.7,alert:0,label:"TASK COMPLETE"},warning:{wave:.45,sparks:12,glitch:.45,flash:.3,burst:.5,alert:.55,label:"WARNING"},error:{wave:.7,sparks:20,glitch:.9,flash:.4,burst:.4,alert:1,label:"ERROR"}},og={idle:"[ STANDBY ]",listening:"[ LISTENING ]",thinking:"[ PROCESSING ]",speaking:"[ RESPONDING ]"};function Xt(i,e,t,n){return i+(e-i)*(1-Math.exp(-t*n))}function bi(i){return i<0?0:i>1?1:i}function Rh(i){let e=1-bi(i);return 1-e*e*e}var ag=class{scene;camera;renderer;audio;config;onDoubleClick=null;root=new Vt;tilt=new Vt;hud=new Vt;colors;uTime=new W(0);uRunnerPhase=new W(0);uWavePhase=new W(0);uWaveAmp=new W(.12);uStreamPhase=new W(0);streamDirection=1;rings=[];reactorMesh;reactorUniforms;reactorAngle=0;spectrumData=new Uint8Array(Ji);spectrumTexture;fxMesh;fxUniforms;coreMesh;coreUniforms;globe;globeUniforms;crosshairs=[];markers=[];tracker;traceMesh=null;traceUniforms;padMesh=null;padUniforms;circuitTraces=om();backdropMesh;backdropUniforms;dust=null;dustUniforms;bokeh=null;bokehUniforms;sparks=null;sparkUniforms;gridMesh;gridUniforms;latticeGroup=new Vt;lattice=[];reticle;reticleUniforms;panels=[];hoveredPanel=null;focusedPanel=null;panelBars=new Float32Array(xl);panelPeaks=new Float32Array(xl);panelClock=0;logLines=[];logCounter=0;statuses=new Map;fps=60;fpsShown=60;fpsShownAt=-1;titleLabel;telemetryLabel;stateText=new Bm;telemetryClock=0;telemetryBars=new Float32Array(Ch);composer;renderPass;bloomPass;hologramPass;outputPass;drawingBufferSize=new oe;scratch=new oe;previousToneMapping;previousToneMappingExposure;previousPixelRatio;previousCamera;state="idle";mood={...ng.idle};elapsed=0;lastFrameTime=0;animationFrameId=null;disposed=!1;flowPhase=0;sweepAngle=Math.PI/2;glitch=0;aberrationKick=0;flash=0;waves=Array.from({length:eg},()=>({radius:0,strength:0,width:.02,speed:0}));analyzer=new xh({bandCount:Ji});syntheticAnalyzer=new xh({bandCount:Ji});syntheticSpectrum=new Uint8Array(1024);silentSpeech=0;drive=0;lastFrame=null;externalLevel=0;externalLevelAt=-1;layout="wide";fitScale=1;lastAspect=0;pointer=new oe;pointerSeenAt=-10;hover=0;hoverTarget=0;tiltCurrent=new oe;dragOffset=new oe;dragVelocity=new oe;drag={active:!1,lastX:0,lastY:0,lastT:0,moved:0,downAt:0};pointerLocal=new oe(99,99);pointerInfluence=0;raycaster=new as;hudPlane=new hi;scratch3=new P;scratchMatrix=new rt;removeListeners=[];pointerInside=!1;pointerPrevious=new oe(99,99);pointerSpeed=0;press=0;ping=0;over=0;zoom=0;zoomTarget=0;zoomAt=-100;depthScale=1;attention=1;windowActive=!0;online=!0;typing=0;burst=0;alertMix=0;gyro=new oe;gyroBase=null;gyroAt=-100;constructor(i,e,t,n={}){this.scene=i,this.camera=e,this.renderer=t,this.audio=n.audio;let s=d=>Object.fromEntries(Object.entries(d??{}).filter(([,u])=>u!==void 0)),{audio:r,color:o,...a}=n,l={...tm(),...s(a)};this.config={...l,color:{...dl(l.palettePreset),...s(o)}},this.colors={primary:new W(new L),secondary:new W(new L),accent:new W(new L),alert:new W(new L),background:new W(new L),backgroundGlow:new W(new L)},this.applyColors(),this.spectrumTexture=new Bs(this.spectrumData,Ji,1,Wr,ii),this.spectrumTexture.minFilter=_t,this.spectrumTexture.magFilter=_t,this.spectrumTexture.wrapS=vi,this.spectrumTexture.needsUpdate=!0,this.previousCamera={fov:e.fov,position:e.position.clone(),quaternion:e.quaternion.clone()},this.camera.fov=VS,this.camera.updateProjectionMatrix(),this.resetCamera(),this.previousToneMapping=t.toneMapping,this.previousToneMappingExposure=t.toneMappingExposure,this.renderer.toneMapping=gn,this.renderer.toneMappingExposure=1.05,this.root.name="jarvis",this.root.add(this.tilt),this.tilt.add(this.hud),this.scene.add(this.root),this.createBackdrop(),this.createFx(),this.createRings(),this.createReactor(),this.createCore(),this.createGlobe(),this.createLattice(),this.createGrid(),this.createCrosshairs(),this.createMarkers(),this.createLabels(),this.createReticle(),this.createParticles(),this.computeFit(!0),this.previousPixelRatio=t.getPixelRatio(),t.setPixelRatio(this.renderScale());let c=t.getSize(new oe),h=new wt(1,1,{type:Ut,samples:this.msaaSamples()});this.composer=new nr(t,h),this.composer.setPixelRatio(t.getPixelRatio()),this.composer.setSize(c.x,c.y),this.renderPass=new sr(i,e),this.bloomPass=new Xn(new oe(c.x,c.y),1.1,.55,.06),this.hologramPass=new Wn(Om),this.outputPass=new vl,this.composer.addPass(this.renderPass),this.composer.addPass(this.bloomPass),this.composer.addPass(this.hologramPass),this.composer.addPass(this.outputPass),t.getDrawingBufferSize(this.drawingBufferSize),this.hologramPass.uniforms.uResolution.value.copy(this.drawingBufferSize),this.stateText.set(og.idle,0),this.log("HOLOGRAPHIC INTERFACE ONLINE"),this.setupPointer(),this.setupEnvironment(),this.setupFontReload(),this.startAnimation()}additive(i){return new ve({side:Wt,transparent:!0,depthWrite:!1,depthTest:!1,blending:Lt,premultipliedAlpha:!0,...i})}createBackdrop(){this.backdropUniforms={uBase:this.colors.background,uGlow:this.colors.backgroundGlow,uSecondary:this.colors.secondary,uResolution:new W(new oe(1,1)),uCenter:new W(new oe(.5,.5)),uTime:this.uTime,uLevel:new W(0)};let i=new ve({uniforms:this.backdropUniforms,vertexShader:km,fragmentShader:zm,depthWrite:!1,depthTest:!1});this.backdropMesh=new Xe(new Tt(1,1),i),this.backdropMesh.frustumCulled=!1,this.backdropMesh.renderOrder=-100,this.backdropMesh.visible=this.config.backdrop,this.root.add(this.backdropMesh)}createFx(){this.fxUniforms={uPrimary:this.colors.primary,uSecondary:this.colors.secondary,uHot:this.colors.accent,uTime:this.uTime,uCore:new W(1),uSweep:new W(0),uSweepAngle:new W(0),uHover:new W(0),uLevel:new W(0),uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase,uWaves:new W(Array.from({length:eg},()=>new vt))},this.fxMesh=new Xe(new Tt(7.6,7.6),this.additive({uniforms:this.fxUniforms,vertexShader:xm,fragmentShader:ym})),this.fxMesh.position.z=-.01,this.fxMesh.renderOrder=1,this.hud.add(this.fxMesh)}createRings(){for(let i of sm()){let e=Math.abs(i.tickLength)*Math.max(1,i.majorScale),t=Math.max(i.width*3,i.nodeSize*.6)+e+.02,n=Math.max(0,i.radius-t),s=i.radius+t,r=Math.min(512,Math.max(64,Math.round(i.radius*180))),o=i.radius*7.31,a={uColor:this.colors[i.role],uHot:this.colors.accent,uOpacity:new W(i.opacity),uRadius:new W(i.radius),uWidth:new W(i.width),uArcStart:new W(i.arcStart),uArcLength:new W(i.arcLength),uReveal:new W(0),uDashCount:new W(i.dashCount),uDashDuty:new W(i.dashDuty),uTickCount:new W(i.tickCount),uTickLength:new W(i.tickLength),uTickWidth:new W(i.tickWidth),uMajorEvery:new W(i.majorEvery),uMajorScale:new W(i.majorScale),uNodeCount:new W(i.nodeCount),uNodeSize:new W(i.nodeSize),uNodeDensity:new W(i.nodeDensity),uMeter:new W(i.meter?1:0),uMeterValue:new W(0),uChase:new W(0),uTime:this.uTime,uGain:new W(1),uSeed:new W(o),uRunners:new W(i.runners),uRunnerSpeed:new W(i.runnerSpeed),uFlowPhase:this.uRunnerPhase,uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase},l=new Xe(new qi(n,s,r,1),this.additive({uniforms:a,vertexShader:_h,fragmentShader:um}));l.position.z=i.z,l.renderOrder=3,this.hud.add(l);let c=null;if(i.wall>0){c={uColor:this.colors[i.role],uHot:this.colors.accent,uOpacity:new W(i.opacity*.85),uHeight:new W(i.wall),uArcStart:a.uArcStart,uArcLength:a.uArcLength,uReveal:a.uReveal,uDashCount:new W(i.meter?0:i.dashCount),uDashDuty:a.uDashDuty,uRunners:a.uRunners,uRunnerSpeed:a.uRunnerSpeed,uFlowPhase:this.uRunnerPhase,uSeed:a.uSeed,uGain:a.uGain,uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase,uRadius:a.uRadius};let h=new Er(i.radius,i.radius,i.wall,r,1,!0);h.rotateX(Math.PI/2);let d=new Xe(h,this.additive({uniforms:c,vertexShader:dm,fragmentShader:fm}));d.position.z=-i.wall/2,d.renderOrder=3,l.add(d)}this.rings.push({spec:i,mesh:l,uniforms:a,wallUniforms:c,angle:0})}}createReactor(){let i=rm(),e=new Nn(1,1,1,3,1,1),t=new Ws;t.index=e.index,t.setAttribute("position",e.getAttribute("position")),t.setAttribute("normal",e.getAttribute("normal")),t.setAttribute("uv",e.getAttribute("uv"));let n=new Float32Array(i.length*4),s=new Float32Array(i.length*4),r=new Float32Array(i.length);i.forEach((a,l)=>{n.set([a.angle,a.radius,a.arc,a.thickness],l*4),s.set([a.row,a.seed,a.z,a.kind],l*4),r[l]=a.depth}),t.setAttribute("aBlock",new Dn(n,4)),t.setAttribute("aMeta",new Dn(s,4)),t.setAttribute("aDepth",new Dn(r,1)),t.instanceCount=i.length,this.reactorUniforms={uSpectrum:new W(this.spectrumTexture),uTime:this.uTime,uRotation:new W(0),uReactivity:new W(this.config.reactivity),uLevel:new W(0),uFocus:new W(1),uBoot:new W(0),uRowCount:new W(5),uPointerAngle:new W(0),uPointerNear:new W(0),uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase,uPrimary:this.colors.primary,uHot:this.colors.accent,uAlert:this.colors.alert,uGain:new W(1)};let o=this.additive({uniforms:this.reactorUniforms,vertexShader:pm,fragmentShader:mm});o.side=Yi,this.reactorMesh=new Xe(t,o),this.reactorMesh.frustumCulled=!1,this.reactorMesh.renderOrder=4,this.hud.add(this.reactorMesh)}createGlobe(){let i=[],e=[];for(let r=1;r<9;r++){let o=r/9*Math.PI,a=Math.sin(o),l=Math.round(150*a)+12;for(let c=0;c<l;c++){let h=c/l*Math.PI*2;i.push(Math.cos(h)*a,Math.cos(o),Math.sin(h)*a),e.push(Math.random())}}let n=12;for(let r=0;r<n;r++){let o=r/n*Math.PI*2;for(let a=1;a<90;a++){let l=a/90*Math.PI;i.push(Math.cos(o)*Math.sin(l),Math.cos(l),Math.sin(o)*Math.sin(l)),e.push(Math.random())}}let s=new ut;s.setAttribute("position",new Ke(i,3)),s.setAttribute("aSeed",new Ke(e,1)),this.globeUniforms={uColor:this.colors.primary,uTime:this.uTime,uRadius:new W(.58),uSize:new W(2.6),uPixelRatio:new W(this.renderer.getPixelRatio()),uDistance:new W(or),uLevel:new W(0),uReveal:new W(0),uOpacity:new W(.32)},this.globe=new xi(s,this.additive({uniforms:this.globeUniforms,vertexShader:gm,fragmentShader:vm})),this.globe.rotation.x=.38,this.globe.renderOrder=2,this.hud.add(this.globe)}createLattice(){let i=[{solid:new Rr(.33,1),opacity:.34,axis:new P(.3,1,.2),speed:.045},{solid:new Pr(.2,0),opacity:.6,axis:new P(-1,.4,.6),speed:-.08}];for(let{solid:e,opacity:t,axis:n,speed:s}of i){let r=new Cr(e,1);e.dispose();let o={uColor:this.colors.primary,uHot:this.colors.accent,uOpacity:new W(0),uHeat:new W(0),uSwell:new W(0)},a=new Sr(r,this.additive({uniforms:o,vertexShader:Um,fragmentShader:Nm}));a.renderOrder=4,this.latticeGroup.add(a),this.lattice.push({lines:a,uniforms:o,axis:n.normalize(),speed:s,opacity:t})}this.latticeGroup.rotation.set(.35,.2,0),this.hud.add(this.latticeGroup)}createGrid(){this.gridUniforms={uColor:this.colors.secondary,uHot:this.colors.primary,uOpacity:new W(0),uLevel:new W(0),uWavePhase:this.uWavePhase,uExtent:new W(new oe(XS,ig)),uCentre:new W(new oe(0,tg)),uPointerX:new W(0),uPointerAmt:new W(0),uWaves:this.fxUniforms.uWaves},this.gridMesh=new Xe(new Tt(16,ig*2),this.additive({uniforms:this.gridUniforms,vertexShader:Dm,fragmentShader:Lm})),this.gridMesh.rotation.x=-Math.PI/2,this.gridMesh.position.set(0,WS,tg),this.gridMesh.frustumCulled=!1,this.gridMesh.renderOrder=0,this.gridMesh.visible=this.config.grid,this.hud.add(this.gridMesh)}createReticle(){this.reticleUniforms={uColor:this.colors.primary,uHot:this.colors.accent,uOpacity:new W(0),uTime:this.uTime,uPress:new W(0),uPing:new W(0),uOver:new W(0)},this.reticle=new Xe(new Tt(1,1),this.additive({uniforms:this.reticleUniforms,vertexShader:Yn,fragmentShader:Fm})),this.reticle.scale.setScalar(.36),this.reticle.position.set(99,99,0),this.reticle.renderOrder=8,this.hud.add(this.reticle)}syncPanels(i){let e=new Set(i.map(n=>n.id));this.panels=this.panels.filter(n=>e.has(n.id)?!0:(this.hud.remove(n.mesh),n.dispose(),!1));let t={uColor:this.colors.primary,uHot:this.colors.accent,uTime:this.uTime};for(let n of i){let s=this.panels.find(o=>o.id===n.id);if(s){s.applyPlacement(n);continue}let r=new Xm(n,t);r.mesh.visible=this.config.panels,this.hud.add(r.mesh),this.panels.push(r)}this.hoveredPanel&&!e.has(this.hoveredPanel.id)&&(this.hoveredPanel=null),this.focusedPanel&&!e.has(this.focusedPanel)&&(this.focusedPanel=null)}createCore(){this.coreUniforms={uPrimary:this.colors.primary,uHot:this.colors.accent,uCore:new W(1)},this.coreMesh=new Xe(new Ei(.04,32,16),this.additive({uniforms:this.coreUniforms,vertexShader:_m,fragmentShader:Mm})),this.coreMesh.renderOrder=5,this.hud.add(this.coreMesh)}createCrosshairs(){for(let t of[0,Math.PI/2]){let n={uColor:this.colors.primary,uOpacity:new W(.9),uHalfLength:new W(4.2),uPlaneHeight:new W(.03),uLineHalf:new W(.0022),uReveal:new W(0),uTime:this.uTime},s=new Xe(new Tt(4.2*2,.03),this.additive({uniforms:n,vertexShader:Yn,fragmentShader:bm}));s.rotation.z=t,s.position.z=.01,s.renderOrder=2,this.hud.add(s),this.crosshairs.push({mesh:s,uniforms:n})}}createMarker(i){let e={uColor:this.colors[i.role],uHot:this.colors.accent,uShape:new W(i.shape==="bracket"?0:i.shape==="square"?1:2),uOpacity:new W(0),uTime:this.uTime,uLevel:new W(0)},t=new Xe(new Tt(1,1),this.additive({uniforms:e,vertexShader:Yn,fragmentShader:Sm}));return t.position.set(i.x,i.y,i.z),t.scale.set(i.width,i.height,1),t.rotation.z=i.rotation,t.renderOrder=5,this.hud.add(t),{spec:i,mesh:t,uniforms:e}}createMarkers(){this.markers=lm().map(i=>this.createMarker(i)),this.tracker=this.createMarker({shape:"caret",x:0,y:1.43,z:.12,width:.045,height:.036,rotation:Math.PI,role:"accent",opacity:0})}buildTraces(i){this.traceMesh&&(this.hud.remove(this.traceMesh),this.traceMesh.geometry.dispose()),this.padMesh&&(this.hud.remove(this.padMesh),this.padMesh.geometry.dispose());let e=[],t=[],n=[],s=[],r=[],o=[];for(let u of i){let f=0;for(let p=1;p<u.points.length;p++){let[y,E]=u.points[p-1],[_,T]=u.points[p];f+=Math.hypot(_-y,T-E)}let g=u.width*.5,x=Math.max(g*3,.012),m=0;for(let p=1;p<u.points.length;p++){let[y,E]=u.points[p-1],[_,T]=u.points[p],w=Math.hypot(_-y,T-E);if(w<1e-5)continue;let v=-(T-E)/w*x,S=(_-y)/w*x,I=e.length/3;e.push(y+v,E+S,fs,y-v,E-S,fs,_+v,T+S,fs,_-v,T-S,fs),t.push(m,m,m+w,m+w),n.push(x,-x,x,-x);for(let R=0;R<4;R++)s.push(f,u.seed,u.boost,g);r.push(I,I+1,I+2,I+2,I+1,I+3),m+=w}if(u.pad){let[p,y]=u.points[u.points.length-1];o.push(p,y,.026,u.seed)}}let a=new ut;a.setAttribute("position",new Ke(e,3)),a.setAttribute("aDist",new Ke(t,1)),a.setAttribute("aSide",new Ke(n,1)),a.setAttribute("aTrace",new Ke(s,4)),a.setIndex(r),this.traceUniforms||(this.traceUniforms={uColor:this.colors.secondary,uPulseColor:this.colors.primary,uTime:this.uTime,uFlow:new W(1),uFlowPhase:new W(0),uPulse:new W(.4),uOpacity:new W(1),uReveal:new W(0),uWaveAmp:this.uWaveAmp,uWavePhase:this.uWavePhase});let l=this.traceMesh?.material??this.additive({uniforms:this.traceUniforms,vertexShader:`
  attribute float aDist;
  attribute float aSide;
  attribute vec4 aTrace; // length, seed, boost, line half-width
  varying float vDist;
  varying float vSide;
  varying vec4 vTrace;
  varying float vRadius;
  void main() {
    vDist = aDist;
    vSide = aSide;
    vTrace = aTrace;
    vRadius = length(position.xy);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,fragmentShader:`
  precision highp float;
  
  #define TAU 6.28318530718
  #define PI 3.14159265359

  float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
  }

  float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
  }

  // Coverage of a band of the given half-width at distance d, given the pixel size.
  float aaBand(float d, float halfWidth, float px) {
    float w = max(halfWidth, px * 0.5);
    float coverage = 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, d);
    return coverage * clamp(halfWidth / w, 0.0, 1.0);
  }

  // A light comet travelling around a circle: sharp head, exponential tail behind it.
  // along: 0..1 around the circle; count: comets per turn; phase: integrated flow; speed:
  // signed turns per unit of phase.
  float comet(float along, float count, float phase, float speed, float seed) {
    if (count < 0.5) return 0.0;
    float dir = speed < 0.0 ? -1.0 : 1.0;
    float f = fract(dir * along * count - phase * abs(speed) + seed);
    return pow(f, 26.0);
  }


  uniform vec3 uColor;
  uniform vec3 uPulseColor;
  uniform float uTime;
  uniform float uFlow;      // +1 outward (speaking), -1 inward (listening)
  uniform float uFlowPhase; // integrated on the CPU so speed changes never jump the pulses
  uniform float uPulse;
  uniform float uOpacity;
  uniform float uReveal;
  uniform float uWaveAmp;
  uniform float uWavePhase;

  varying float vDist;
  varying float vSide;
  varying vec4 vTrace;
  varying float vRadius;

  void main() {
    float len = vTrace.x;
    float seed = vTrace.y;
    float boost = vTrace.z;

    // vSide is the world-space offset from the centre line; the ribbon is wider than the line
    // so a one-pixel trace never loses fragments to rasterisation.
    float across = aaBand(abs(vSide), vTrace.w, fwidth(vSide));
    float glow = aaBand(abs(vSide), vTrace.w * 3.0, fwidth(vSide)) * 0.25;

    // Drawn in from the ring outward during boot.
    float reveal = 1.0 - smoothstep(uReveal * (len + 0.2) - 0.2, uReveal * (len + 0.2), vDist);

    float base = 0.24 * smoothstep(0.0, 0.06, vDist);

    // Pulses: a sharp head with an exponential tail behind it.
    float s = uFlow >= 0.0 ? vDist : len - vDist;
    float phase = uFlowPhase * (0.45 + seed * 0.55);
    float period = len + 0.8;
    float head = mod(phase + seed * period, period) - 0.4;
    float d = head - s;
    float pulse = d > 0.0 ? exp(-d * 9.0) : exp(d * 70.0);
    // Second, offset pulse on longer traces.
    float head2 = mod(phase + (seed + 0.5) * period, period) - 0.4;
    float d2 = head2 - s;
    pulse = max(pulse, (d2 > 0.0 ? exp(-d2 * 9.0) : exp(d2 * 70.0)) * step(1.0, len));

    float wave = 1.0 + uWaveAmp * sin(vRadius * 7.0 - uWavePhase);
    float energy = (base * uOpacity * wave * across + pulse * uPulse * (across + glow)) * boost * reveal;
    vec3 colour = mix(uColor, uPulseColor, clamp(pulse * uPulse, 0.0, 1.0));
    gl_FragColor = vec4(colour * energy, clamp(energy, 0.0, 1.0));
  }
`});this.traceMesh=new Xe(a,l),this.traceMesh.frustumCulled=!1,this.traceMesh.renderOrder=2,this.hud.add(this.traceMesh);let c=new Tt(1,1),h=new Ws;h.index=c.index,h.setAttribute("position",c.getAttribute("position")),h.setAttribute("aPad",new Dn(new Float32Array(o),4)),h.instanceCount=o.length/4,this.padUniforms||(this.padUniforms={uColor:this.colors.primary,uTime:this.uTime,uOpacity:new W(.85),uReveal:new W(0)});let d=this.padMesh?.material??this.additive({uniforms:this.padUniforms,vertexShader:`
  attribute vec4 aPad; // x, y, size, seed
  uniform float uTime;
  varying vec2 vUv;
  varying float vSeed;
  void main() {
    vUv = position.xy + 0.5;
    vSeed = aPad.w;
    vec3 p = vec3(aPad.xy + position.xy * aPad.z, 0.0);
    gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
  }
`,fragmentShader:`
  precision highp float;
  
  #define TAU 6.28318530718
  #define PI 3.14159265359

  float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
  }

  float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
  }

  // Coverage of a band of the given half-width at distance d, given the pixel size.
  float aaBand(float d, float halfWidth, float px) {
    float w = max(halfWidth, px * 0.5);
    float coverage = 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, d);
    return coverage * clamp(halfWidth / w, 0.0, 1.0);
  }

  // A light comet travelling around a circle: sharp head, exponential tail behind it.
  // along: 0..1 around the circle; count: comets per turn; phase: integrated flow; speed:
  // signed turns per unit of phase.
  float comet(float along, float count, float phase, float speed, float seed) {
    if (count < 0.5) return 0.0;
    float dir = speed < 0.0 ? -1.0 : 1.0;
    float f = fract(dir * along * count - phase * abs(speed) + seed);
    return pow(f, 26.0);
  }

  uniform vec3 uColor;
  uniform float uTime;
  uniform float uOpacity;
  uniform float uReveal;
  varying vec2 vUv;
  varying float vSeed;
  void main() {
    vec2 q = abs(vUv - 0.5) * 2.0;
    float sdf = max(q.x, q.y);
    float px = fwidth(sdf);
    float outline = 1.0 - smoothstep(0.16, 0.16 + px * 1.5, abs(sdf - 0.78));
    float centre = 1.0 - smoothstep(0.28, 0.28 + px * 1.5, sdf);
    // Smooth blink rather than an on/off step: it breathes instead of strobing.
    float blink = 0.55 + 0.45 * smoothstep(-0.4, 0.4, sin(uTime * (1.5 + vSeed * 3.0) + vSeed * 40.0));
    float energy = (outline * 0.55 + centre * blink * 0.7) * uOpacity * uReveal;
    gl_FragColor = vec4(uColor * energy, clamp(energy, 0.0, 1.0));
  }
`});this.padMesh=new Xe(h,d),this.padMesh.frustumCulled=!1,this.padMesh.position.z=fs,this.padMesh.renderOrder=2,this.hud.add(this.padMesh)}createLabels(){let i=yh(this.layout),e={uColor:this.colors.primary,uHot:this.colors.accent,uTime:this.uTime};this.titleLabel=new Sh(i.title,e),this.telemetryLabel=new Sh(i.telemetry,e),this.hud.add(this.titleLabel.mesh,this.telemetryLabel.mesh),this.titleLabel.mesh.visible=this.config.labels,this.telemetryLabel.mesh.visible=this.config.labels}createParticles(){this.disposeParticles();let i=vh[this.config.quality],e=this.renderer.getPixelRatio(),t=cm(i.dust),n=new ut,s=new Float32Array(t.length*4),r=new Float32Array(t.length),o=new Float32Array(t.length);if(t.forEach((u,f)=>{s.set([u.x,u.y,u.z,u.seed],f*4),r[f]=u.kind,o[f]=u.stream??0}),n.setAttribute("position",new He(new Float32Array(t.length*3),3)),n.setAttribute("aDust",new He(s,4)),n.setAttribute("aKind",new He(r,1)),n.setAttribute("aStream",new He(o,1)),this.dustUniforms={uColor:this.colors.primary,uAlert:this.colors.alert,uTime:this.uTime,uSpeed:new W(1),uSize:new W(2.4),uStreamPhase:this.uStreamPhase,uPointer:new W(this.pointerLocal),uPointerAmt:new W(0),uPixelRatio:new W(e),uLevel:new W(0),uDistance:new W(or),uOpacity:new W(.85)},this.dust=new xi(n,this.additive({uniforms:this.dustUniforms,vertexShader:Tm,fragmentShader:Am})),this.dust.frustumCulled=!1,this.dust.renderOrder=0,this.hud.add(this.dust),i.bokeh>0){let u=hm(i.bokeh),f=new ut,g=new Float32Array(u.length*4),x=new Float32Array(u.length);u.forEach((m,p)=>{g.set([m.x,m.y,m.z,m.seed],p*4),x[p]=m.kind}),f.setAttribute("position",new He(new Float32Array(u.length*3),3)),f.setAttribute("aDust",new He(g,4)),f.setAttribute("aKind",new He(x,1)),this.bokehUniforms={uColor:this.colors.primary,uAlert:this.colors.alert,uTime:this.uTime,uSize:new W(72),uPixelRatio:new W(e),uLevel:new W(0),uDistance:new W(or),uOpacity:new W(1)},this.bokeh=new xi(f,this.additive({uniforms:this.bokehUniforms,vertexShader:Em,fragmentShader:Cm})),this.bokeh.frustumCulled=!1,this.bokeh.renderOrder=7,this.tilt.add(this.bokeh)}let a=i.sparks,l=new Float32Array(a*3),c=new Float32Array(a),h=new ut;h.setAttribute("position",new He(l,3).setUsage(Qa)),h.setAttribute("aLife",new He(c,1).setUsage(Qa)),this.sparkUniforms={uColor:this.colors.primary,uHot:this.colors.accent,uSize:new W(4.5),uPixelRatio:new W(e),uDistance:new W(or)};let d=new xi(h,this.additive({uniforms:this.sparkUniforms,vertexShader:Rm,fragmentShader:Pm}));d.frustumCulled=!1,d.renderOrder=6,this.hud.add(d),this.sparks={points:d,positions:l,velocities:new Float32Array(a*3),life:c,decay:new Float32Array(a),cursor:0}}disposeParticles(){for(let i of[this.dust,this.bokeh,this.sparks?.points??null])i&&(i.parent?.remove(i),i.geometry.dispose(),i.material.dispose());this.dust=null,this.bokeh=null,this.sparks=null}setupPointer(){if(typeof window>"u")return;let i=this.renderer.domElement,e=l=>{let c=i.getBoundingClientRect();if(c.width<=0||c.height<=0)return!1;let h=(l.clientX-c.left)/c.width*2-1,d=-((l.clientY-c.top)/c.height*2-1);this.pointer.set(Oe.clamp(h,-1.2,1.2),Oe.clamp(d,-1.2,1.2)),this.pointerSeenAt=this.elapsed,this.pointerInside=Math.abs(h)<=1&&Math.abs(d)<=1;let u=c.height/this.visibleHeight(),f=this.fitScale*this.config.scale*u,g=l.clientX-(c.left+c.width/2),x=l.clientY-(c.top+c.height/2);return this.hoverTarget=Math.hypot(g,x)<f*1.15?1:0,!0},t=l=>{if(e(l)&&this.drag.active){let c=performance.now(),h=l.clientX-this.drag.lastX,d=l.clientY-this.drag.lastY,u=Math.max(.008,(c-this.drag.lastT)/1e3);this.drag.lastX=l.clientX,this.drag.lastY=l.clientY,this.drag.lastT=c,this.drag.moved+=Math.abs(h)+Math.abs(d),this.dragOffset.x=Oe.clamp(this.dragOffset.x+h*.0055,-1.35,1.35),this.dragOffset.y=Oe.clamp(this.dragOffset.y+d*.0055,-.95,.95),this.dragVelocity.x=Oe.lerp(this.dragVelocity.x,h*.0055/u,.35),this.dragVelocity.y=Oe.lerp(this.dragVelocity.y,d*.0055/u,.35)}},n=l=>{if(l.button!==0)return;e(l);let c=performance.now();this.drag={active:!0,lastX:l.clientX,lastY:l.clientY,lastT:c,moved:0,downAt:c},this.dragVelocity.set(0,0)},s=()=>{this.drag.active&&(this.drag.active=!1,!(this.drag.moved>=6||performance.now()-this.drag.downAt>=350)&&(this.ping=1,this.hoveredPanel?this.focusPanel(this.hoveredPanel.id===this.focusedPanel?null:this.hoveredPanel.id):this.focusedPanel?this.focusPanel(null):this.hoverTarget>0?this.pulse():this.tap()))},r=l=>{let c=l.deltaMode===1?l.deltaY*32:l.deltaY;this.zoomTarget=Oe.clamp(this.zoomTarget-c*.0012,-.3,1),this.zoomAt=this.elapsed},o=()=>{this.onDoubleClick?.()},a=()=>{this.hoverTarget=0,this.pointerInside=!1};window.addEventListener("pointermove",t,{passive:!0}),i.addEventListener("pointerdown",n),window.addEventListener("pointerup",s),i.addEventListener("dblclick",o),i.addEventListener("pointerleave",a),i.addEventListener("wheel",r,{passive:!0}),this.removeListeners.push(()=>i.removeEventListener("wheel",r),()=>window.removeEventListener("pointermove",t),()=>i.removeEventListener("pointerdown",n),()=>window.removeEventListener("pointerup",s),()=>i.removeEventListener("dblclick",o),()=>i.removeEventListener("pointerleave",a))}setupEnvironment(){if(typeof window>"u")return;this.windowActive=typeof document>"u"||!document.hidden&&document.hasFocus(),this.online=typeof navigator>"u"||navigator.onLine!==!1;let i=a=>{if(a.key==="Escape"){this.focusedPanel&&this.focusPanel(null);return}a.repeat||a.ctrlKey||a.metaKey||a.altKey||this.keystroke()},e=()=>{this.windowActive||(this.windowActive=!0,this.spawnShockwave(.35),this.flash=Math.max(this.flash,.45))},t=()=>{this.windowActive=!1},n=()=>{document.hidden?t():e()},s=()=>{this.online=!0,this.signal("success","UPLINK RESTORED")},r=()=>{this.online=!1,this.signal("error","UPLINK LOST")},o=a=>{a.beta===null||a.gamma===null||(this.gyroBase||(this.gyroBase={beta:a.beta,gamma:a.gamma}),this.gyroBase.beta+=(a.beta-this.gyroBase.beta)*.01,this.gyroBase.gamma+=(a.gamma-this.gyroBase.gamma)*.01,this.gyro.set(Oe.clamp((a.gamma-this.gyroBase.gamma)/25,-1,1),Oe.clamp((a.beta-this.gyroBase.beta)/25,-1,1)),this.gyroAt=this.elapsed)};window.addEventListener("keydown",i),window.addEventListener("focus",e),window.addEventListener("blur",t),document.addEventListener("visibilitychange",n),window.addEventListener("online",s),window.addEventListener("offline",r),window.addEventListener("deviceorientation",o),this.removeListeners.push(()=>window.removeEventListener("keydown",i),()=>window.removeEventListener("focus",e),()=>window.removeEventListener("blur",t),()=>document.removeEventListener("visibilitychange",n),()=>window.removeEventListener("online",s),()=>window.removeEventListener("offline",r),()=>window.removeEventListener("deviceorientation",o))}setupFontReload(){if(typeof document>"u"||!document.fonts)return;let i=()=>{this.titleLabel.invalidate(),this.telemetryLabel.invalidate();for(let e of this.panels)e.invalidate()};document.fonts.addEventListener("loadingdone",i),this.removeListeners.push(()=>document.fonts.removeEventListener("loadingdone",i)),document.fonts.ready.then(i)}visibleHeight(){return 2*Math.tan(Oe.degToRad(this.camera.fov)/2)*or}computeFit(i=!1){let e=this.camera.aspect||1;if(!i&&e===this.lastAspect)return;this.lastAspect=e;let t=this.visibleHeight(),n=t*e,s=e>=1.05?"wide":"stacked";if(!this.config.labels&&!this.config.panels?this.fitScale=.31*Math.min(t,n):s==="wide"?this.fitScale=Math.min(.31*t,n/5.8):this.fitScale=Math.min(.3*n,t/4.6),i||s!==this.layout||!this.traceMesh){this.layout=s,this.buildTraces([...this.circuitTraces,...am(s)]);let r=yh(s);this.titleLabel.applyPlacement(r.title),this.telemetryLabel.applyPlacement(r.telemetry)}this.syncPanels(Wm(s,t/(2*this.fitScale)))}resetCamera(){this.camera.position.set(0,0,or-this.zoom*qS),this.camera.up.set(0,1,0),this.camera.lookAt(0,0,0)}startAnimation(){let i=_i(),e=t=>{if(this.disposed||(this.animationFrameId=requestAnimationFrame(e),!i(t)))return;let n=this.lastFrameTime===0?1/60:Math.min((t-this.lastFrameTime)/1e3,.05);this.lastFrameTime=t,this.update(n),this.composer.render(n)};this.animationFrameId=requestAnimationFrame(e)}stopAnimation(){this.animationFrameId!==null&&(cancelAnimationFrame(this.animationFrameId),this.animationFrameId=null)}readAudio(i){let e=this.audio?.getFrequencyData()??new Uint8Array(0),t=this.audio?.getAudioContext?.()?.sampleRate??48e3,n=this.analyzer.analyze(e,t,i*1e3);return this.state==="speaking"&&!n.active?this.silentSpeech+=i:this.silentSpeech=0,this.silentSpeech>GS?(im(this.elapsed,48e3,this.syntheticSpectrum),n=this.syntheticAnalyzer.analyze(this.syntheticSpectrum,48e3,i*1e3)):this.state!=="speaking"&&this.syntheticAnalyzer.reset(),!n.active&&this.elapsed-this.externalLevelAt<.25&&(n={...n,level:Math.max(n.level,this.externalLevel)}),n}update(i){this.elapsed+=i;let e=this.elapsed;this.uTime.value=e,this.fps=Xt(this.fps,1/Math.max(i,.001),2,i),this.resetCamera(),this.computeFit(),this.syncComposerSize();let t=this.readAudio(i);this.lastFrame=t;let n=this.config.reactivity,s=this.state==="speaking"?1:.7,r=t.level*n*s;this.drive=Xt(this.drive,r,r>this.drive?30:9,i);let o=this.drive;for(let C=0;C<Ji;C++)this.spectrumData[C]=Math.round(bi((t.spectrum[C]??0)*s)*255);this.spectrumTexture.needsUpdate=!0,t.onset>0&&n>0&&(this.spawnShockwave(.1+t.onset*.22*Math.min(1.5,n)),this.spawnSparks(Math.round(4+t.onset*16*Math.min(1.5,n)),t),this.glitch=Math.max(this.glitch,t.onset*.22),this.aberrationKick=Math.max(this.aberrationKick,t.onset*.8));let a=ng[this.state],l=this.mood;for(let C of Object.keys(a))l[C]=Xt(l[C],a[C],C==="spin"?2.2:3.5,i);this.glitch*=Math.exp(-i*7),this.aberrationKick*=Math.exp(-i*5),this.flash*=Math.exp(-i*4),this.hover=Xt(this.hover,this.hoverTarget,6,i),this.typing*=Math.exp(-i*2.4),this.burst*=Math.exp(-i*1.7),this.alertMix*=Math.exp(-i*1.1),this.ping*=Math.exp(-i*3.2),this.press=Xt(this.press,this.drag.active?1:0,18,i);let c=this.windowActive||this.state!=="idle"||o>.05||this.elapsed-this.pointerSeenAt<3;this.attention=Xt(this.attention,c?1:.7,c?5:1.2,i);let h=Rh(e/1.4),d=.6+l.glow*.55+this.hover*.12,u=this.config.intensity*this.attention;this.uRunnerPhase.value+=i*(.18+l.chase*.5+o*.9+this.typing*.9+this.burst*1.4)*this.config.rotationSpeed,this.uWavePhase.value+=i*(1.1+o*7+l.chase*2),this.uWaveAmp.value=Xt(this.uWaveAmp.value,.1+o*.55+l.chase*.12,6,i),this.streamDirection=Xt(this.streamDirection,l.flow>=0?1:-1,2,i),this.uStreamPhase.value+=i*(.05+o*.3+Math.abs(l.flow)*.04)*this.streamDirection,this.updateTilt(i),this.updatePointerLocal(i),this.updateDepth(i),this.updatePointerFeedback(i);let f=1+Math.sin(e*.8)*.004+o*.014;this.hud.scale.setScalar(this.fitScale*this.config.scale*(.86+.14*h)*f);let g=l.spin*this.config.rotationSpeed*(1+this.typing*.5),x=this.pointerLocal.length(),m=Math.max(l.meter*(.75+.25*Math.sin(e*1.4)),Math.min(1,o*1.2));for(let C of this.rings){if(C.angle+=C.spec.speed*g*i,C.spec.gyroTilt>0){let H=e*C.spec.gyroSpeed*this.config.rotationSpeed+C.spec.radius*3;C.mesh.rotation.set(C.spec.gyroTilt*Math.cos(H),C.spec.gyroTilt*Math.sin(H),C.angle)}else C.mesh.rotation.z=C.angle;let k=Rh((e-C.spec.bootDelay)/.9);C.uniforms.uReveal.value=k;let X=this.pointerInfluence*Math.exp(-Math.pow((x-C.spec.radius)/.07,2));C.uniforms.uGain.value=(d+o*C.spec.audioGain*.6+X*.8)*Math.sqrt(u),C.mesh.position.z=C.spec.z*this.depthScale,C.spec.meter&&(C.uniforms.uMeterValue.value=m,C.uniforms.uChase.value=l.chase)}this.reactorAngle+=.035*g*i,this.reactorMesh.rotation.z=this.reactorAngle;let p=this.reactorUniforms;p.uRotation.value=this.reactorAngle,p.uReactivity.value=n,p.uLevel.value=o,p.uFocus.value=l.focus*(1+o*.012),p.uBoot.value=bi((e-.2)/1.1),p.uGain.value=(.64+l.glow*.42+this.hover*.3+this.flash*.6)*Math.sqrt(u),p.uPointerAngle.value=Math.atan2(this.pointerLocal.y,this.pointerLocal.x),p.uPointerNear.value=this.pointerInfluence*Math.exp(-Math.pow((x-.9)/.35,2)),this.globe.rotation.y+=i*(.12+l.chase*.9+o*.4)*this.config.rotationSpeed,this.globeUniforms.uLevel.value=o,this.globeUniforms.uReveal.value=bi((e-.3)/1.2),this.globeUniforms.uOpacity.value=(.38+l.glow*.15)*Math.sqrt(u);let y=bi((e-.5)/1.2),E=l.core*(.5+.5*Math.sin(e*6.2));for(let C of this.lattice){let k=C.speed*(1+l.chase*6+o*3+this.typing*1.5)*this.config.rotationSpeed;C.lines.rotateOnAxis(C.axis,k*Math.PI*2*i),C.uniforms.uOpacity.value=C.opacity*y*(.6+l.glow*.5+o*.9+this.flash)*Math.sqrt(u),C.uniforms.uHeat.value=o*.9+E*.45+this.flash,C.uniforms.uSwell.value=o*.2+E*.05+this.flash*.12}this.latticeGroup.position.z=.12*this.depthScale;let _=l.core*(.5+.5*Math.sin(e*6.2)),T=(1+_*1.4+o*2.2+this.flash*2)*h*u;this.coreUniforms.uCore.value=T,this.coreMesh.scale.setScalar(1+o*.5+_*.25),this.sweepAngle-=i*2.2;let w=this.fxUniforms;w.uCore.value=T*.55,w.uSweep.value=l.sweep*h,w.uSweepAngle.value=this.sweepAngle,w.uHover.value=this.hover,w.uLevel.value=o,this.updateWaves(i);let v=bi((e-.8)/1.1);this.flowPhase+=i*(.35+Math.abs(l.flow)*.55+o*1.8+this.typing*1.2+this.burst*2.5);let S=this.traceUniforms;S.uFlow.value=l.flow>=0?1:-1,S.uFlowPhase.value=this.flowPhase,S.uPulse.value=(.25+Math.abs(l.flow)*.35+o*.9+l.chase*.3+this.typing*.5+this.burst*1.2)*Math.sqrt(u),S.uReveal.value=v,this.padUniforms.uReveal.value=v,this.traceMesh&&(this.traceMesh.position.z=fs*(this.depthScale-1)),this.padMesh&&(this.padMesh.position.z=fs*this.depthScale);for(let{uniforms:C}of this.crosshairs)C.uReveal.value=Rh((e-.15)/1.2);let I=bi((e-.9)/.5);for(let C of this.markers)C.uniforms.uOpacity.value=C.spec.opacity*I*(.85+d*.15),C.uniforms.uLevel.value=o,C.mesh.position.z=C.spec.z*this.depthScale;this.updateTracker(i),this.titleLabel.mesh.position.z=.35*this.depthScale,this.telemetryLabel.mesh.position.z=.35*this.depthScale,this.updateLabels(i,t,e),this.updatePanels(i,t,e,(.75+l.glow*.3)*Math.sqrt(u));let R=this.gridUniforms;R.uOpacity.value=bi((e-1)/1.4)*(.55+l.glow*.5)*Math.sqrt(u),R.uLevel.value=o,R.uPointerX.value=this.pointerLocal.x,R.uPointerAmt.value=this.pointerInside?this.pointerInfluence:0,this.dustUniforms.uSpeed.value=l.dust*this.config.rotationSpeed+o*1.5,this.dustUniforms.uLevel.value=o,this.dustUniforms.uPointerAmt.value=this.pointerInfluence,this.dustUniforms.uOpacity.value=.85*h,this.bokeh&&(this.bokehUniforms.uLevel.value=o,this.bokehUniforms.uOpacity.value=h),this.updateSparks(i),this.backdropUniforms.uLevel.value=o,this.backdropUniforms.uResolution.value.copy(this.drawingBufferSize);let U=vh[this.config.quality];this.bloomPass.strength=(.38+l.glow*.3+o*.7+this.flash*.6)*u*U.bloomScale,this.bloomPass.radius=.34+o*.12,this.bloomPass.threshold=.2;let F=this.hologramPass.uniforms;F.uTime.value=e,F.uAberration.value=4e-4+this.aberrationKick*.003,F.uGlitch.value=this.glitch,F.uGrain.value=U.grain?.008:0,F.uVignette.value=this.config.backdrop?.35:0;let O=Math.sin(e*.73)>.995?.9:1;F.uFlicker.value=(.988+.012*Math.sin(e*47))*O,F.uAlert.value.copy(this.colors.alert.value),F.uAlertMix.value=Math.min(.85,this.alertMix)}updateTilt(i){this.drag.active||(this.dragVelocity.x+=(-7*this.dragOffset.x-3.6*this.dragVelocity.x)*i,this.dragVelocity.y+=(-7*this.dragOffset.y-3.6*this.dragVelocity.y)*i,this.dragOffset.addScaledVector(this.dragVelocity,i),this.dragOffset.x=Oe.clamp(this.dragOffset.x,-1.5,1.5),this.dragOffset.y=Oe.clamp(this.dragOffset.y,-1.1,1.1));let e=this.config.parallax,t=bi(1-(this.elapsed-this.pointerSeenAt-4)/2),n=this.elapsed,s=Math.sin(n*.31)*.035,r=Math.cos(n*.27)*.025,o=bi(1-(this.elapsed-this.gyroAt-1)),a=(this.pointer.x*.36*t+this.gyro.x*.3*o+s)*e+this.dragOffset.x,l=(-this.pointer.y*.26*t+this.gyro.y*.22*o+r)*e+this.dragOffset.y;this.tiltCurrent.x=Xt(this.tiltCurrent.x,a,this.drag.active?16:5,i),this.tiltCurrent.y=Xt(this.tiltCurrent.y,l,this.drag.active?16:5,i),this.tilt.rotation.set(this.tiltCurrent.y,this.tiltCurrent.x,0)}updatePointerLocal(i){let e=this.elapsed-this.pointerSeenAt<2.5;if(this.pointerInfluence=Xt(this.pointerInfluence,e?1:0,e?4:1.5,i),!e)return;this.hud.updateWorldMatrix(!0,!1),this.raycaster.setFromCamera(this.pointer,this.camera);let t=this.scratch3.set(0,0,1).transformDirection(this.hud.matrixWorld),n=new P().setFromMatrixPosition(this.hud.matrixWorld);this.hudPlane.setFromNormalAndCoplanarPoint(t,n);let s=this.raycaster.ray.intersectPlane(this.hudPlane,n);s&&(s.applyMatrix4(this.scratchMatrix.copy(this.hud.matrixWorld).invert()),this.pointerLocal.set(s.x,s.y))}updateDepth(i){this.elapsed-this.zoomAt>8&&(this.zoomTarget=Xt(this.zoomTarget,0,1.2,i)),this.zoom=Xt(this.zoom,this.zoomTarget,6,i);let e=Math.min(1,Math.hypot(this.tiltCurrent.x,this.tiltCurrent.y)/.9),t=this.config.depth*(1+Math.max(0,this.zoom)*.9+e*.8);this.depthScale=Xt(this.depthScale,t,5,i)}updatePointerFeedback(i){let e=null;if(this.config.panels&&this.pointerInside&&this.pointerInfluence>.05){this.raycaster.setFromCamera(this.pointer,this.camera);let r=1/0;for(let o of this.panels){let a=this.raycaster.intersectObject(o.mesh,!1)[0];a&&a.distance<r&&(r=a.distance,e=o)}}e!==this.hoveredPanel&&(this.hoveredPanel=e,this.renderer.domElement.style.cursor=e?"pointer":"");let t=this.pointerPrevious.distanceTo(this.pointerLocal);this.pointerPrevious.copy(this.pointerLocal),this.pointerSpeed=Xt(this.pointerSpeed,t<4?t/Math.max(i,.001):0,10,i),this.pointerInside&&this.pointerSpeed>3.2&&this.pointerInfluence>.5&&this.spawnSparksAt(this.pointerLocal.x,this.pointerLocal.y,1,.25),this.over=Xt(this.over,e||this.hoverTarget>0?1:0,10,i);let n=this.reticleUniforms,s=this.pointerInside?this.pointerInfluence:0;n.uOpacity.value=Xt(n.uOpacity.value,s*.9,8,i),n.uPress.value=this.press,n.uPing.value=this.ping,n.uOver.value=this.over,this.reticle.position.set(this.pointerLocal.x,this.pointerLocal.y,0)}updatePanels(i,e,t,n){if(this.panels.length===0)return;let s=this.focusedPanel;for(let o of this.panels)o.update(i,{hovered:o===this.hoveredPanel,focused:o.id===s,dimmed:s!==null&&o.id!==s,depth:this.depthScale,time:t,gain:n});if(!this.config.panels)return;let r=Ji/xl;for(let o=0;o<xl;o++){let a=0;for(let l=Math.floor(o*r);l<Math.floor((o+1)*r);l++)a=Math.max(a,e.spectrum[l]??0);this.panelBars[o]=a,this.panelPeaks[o]=Math.max(a,this.panelPeaks[o]-i*.45)}if(Math.floor(t)!==this.fpsShownAt&&(this.fpsShownAt=Math.floor(t),this.fpsShown=Math.round(this.fps)),this.panelClock+=i,!(this.panelClock<1/20)){this.panelClock=0;for(let o of this.panels)switch(o.id){case"spectrum":{let a={bars:this.panelBars,peaks:this.panelPeaks,db:e.db,hz:e.peakHz,active:e.active};o.draw(qm(a),(l,c,h)=>Ym(l,c,h,a));break}case"waveform":{let a=e.active?`live|${Math.floor(t*20)}`:"idle";o.draw(a,(l,c,h)=>Zm(l,c,h,{spectrum:e.spectrum,level:e.level,time:t,active:e.active}));break}case"systems":{let a=[{label:"CORE",value:sg[this.state],hot:this.state!=="idle"},{label:"VOICE",value:e.active?"LIVE":"SILENT",hot:e.active},...this.statuses.values(),{label:"UPLINK",value:this.online?"ONLINE":"OFFLINE",hot:this.online},{label:"RENDER",value:`${this.fpsShown} FPS`,hot:!1}],l=a.map(c=>`${c.label}:${c.value}:${c.hot?1:0}`).join("|");o.draw(l,(c,h,d)=>Km(c,h,d,a));break}case"log":{let a=this.logLines[this.logLines.length-1],l=`${a?.id??0}|${Eh(a,t)}`;o.draw(l,(c,h,d)=>jm(c,h,d,this.logLines,t));break}case"tracking":{let a={x:this.pointerLocal.x,y:this.pointerLocal.y,active:this.pointerInside&&this.pointerInfluence>.3,yaw:this.tiltCurrent.x,pitch:this.tiltCurrent.y,zoom:1+this.zoom};o.draw($m(a),(l,c,h)=>Jm(l,c,h,a));break}case"chrono":{let a=new Date;o.draw(`${Math.floor(a.getTime()/1e3)}`,(l,c,h)=>Qm(l,c,h,a,t));break}}}}updateTracker(i){let e=this.elapsed-this.pointerSeenAt<2.5&&this.pointer.lengthSq()>4e-4?1:0,t=this.tracker.uniforms;t.uOpacity.value=Xt(t.uOpacity.value,e*.95,5,i);let n=this.camera.aspect||1,s=Math.atan2(this.pointer.y,this.pointer.x*n),r=this.tracker.mesh,o=Math.atan2(r.position.y,r.position.x),a=s-o;a=Math.atan2(Math.sin(a),Math.cos(a));let l=o+a*(1-Math.exp(-8*i));r.position.set(Math.cos(l)*1.43,Math.sin(l)*1.43,.12),r.rotation.z=l-Math.PI/2}updateLabels(i,e,t){if(!this.config.labels)return;let n=bi((t-.9)/.9),s=this.stateText.read(t);this.titleLabel.update(`${this.config.title}|${s}|${n.toFixed(2)}|${this.titleLabel.align}`,(l,c,h)=>{Hm(l,c,h,this.titleLabel.align,{title:this.config.title,state:s,subtitle:"VOICE INTERFACE  \xB7  ONLINE",reveal:n})});let r=bi((t-.85)/.3);if(this.titleLabel.material.uniforms.uOpacity.value=r,this.telemetryLabel.material.uniforms.uOpacity.value=bi((t-1.2)/.4),this.telemetryClock+=i,this.telemetryClock<1/12)return;this.telemetryClock=0;let o=Ji/Ch;for(let l=0;l<Ch;l++){let c=0;for(let h=Math.floor(l*o);h<Math.floor((l+1)*o);h++)c=Math.max(c,e.spectrum[h]??0);this.telemetryBars[l]=c}let a={db:e.db,hz:e.peakHz,uptimeSeconds:t,bars:this.telemetryBars,active:e.active};this.telemetryLabel.update(`${Vm(a)}|${this.telemetryLabel.align}`,(l,c,h)=>{Gm(l,c,h,this.telemetryLabel.align,a)})}spawnShockwave(i){let e=this.waves[0];for(let t of this.waves)t.strength<e.strength&&(e=t);e.radius=.8,e.strength=Math.min(1.2,i),e.width=.012,e.speed=1.4+i*1.1}updateWaves(i){let e=this.fxUniforms.uWaves.value;this.waves.forEach((t,n)=>{t.strength>.001&&(t.radius+=t.speed*i,t.speed*=Math.exp(-i*.6),t.width+=i*.025,t.strength*=Math.exp(-i*2.2),t.radius>3.8&&(t.strength=0)),e[n].set(t.radius,t.strength,t.width,0)})}spawnSparks(i,e){let t=this.sparks;if(!t)return;let n=t.life.length;for(let s=0;s<i;s++){let r=Math.random();if(e){let d=Math.floor(Math.random()*Ji),u=Math.floor(Math.random()*Ji);r=((e.spectrum[d]??0)>=(e.spectrum[u]??0)?d:u)/Ji}let o=Math.PI/2+(Math.random()<.5?-1:1)*r*Math.PI,a=.9+(Math.random()-.5)*.12,l=t.cursor;t.cursor=(t.cursor+1)%n,t.positions[l*3]=Math.cos(o)*a,t.positions[l*3+1]=Math.sin(o)*a,t.positions[l*3+2]=(Math.random()-.5)*.08;let c=.5+Math.random()*1.3,h=(Math.random()-.5)*.6;t.velocities[l*3]=Math.cos(o)*c-Math.sin(o)*h,t.velocities[l*3+1]=Math.sin(o)*c+Math.cos(o)*h,t.velocities[l*3+2]=(Math.random()-.3)*.4,t.life[l]=1,t.decay[l]=.8+Math.random()*1.2}}spawnSparksAt(i,e,t,n){let s=this.sparks;if(!s)return;let r=s.life.length;for(let o=0;o<t;o++){let a=Math.random()*Math.PI*2,l=n*(.4+Math.random()*.9),c=s.cursor;s.cursor=(s.cursor+1)%r,s.positions[c*3]=i,s.positions[c*3+1]=e,s.positions[c*3+2]=.04,s.velocities[c*3]=Math.cos(a)*l,s.velocities[c*3+1]=Math.sin(a)*l,s.velocities[c*3+2]=(Math.random()-.3)*.3,s.life[c]=1,s.decay[c]=1.3+Math.random()*1.6}}updateSparks(i){let e=this.sparks;if(!e)return;let t=Math.exp(-i*1.6),n=!1;for(let s=0;s<e.life.length;s++)if(!(e.life[s]<=0)){n=!0,e.life[s]=Math.max(0,e.life[s]-i*e.decay[s]);for(let r=0;r<3;r++){let o=s*3+r;e.positions[o]=e.positions[o]+e.velocities[o]*i,e.velocities[o]=e.velocities[o]*t}}n&&(e.points.geometry.getAttribute("position").needsUpdate=!0,e.points.geometry.getAttribute("aLife").needsUpdate=!0)}syncComposerSize(){let i=this.renderer.getDrawingBufferSize(this.scratch);if(i.equals(this.drawingBufferSize))return;this.drawingBufferSize.copy(i);let e=this.renderer.getSize(this.scratch);this.composer.setPixelRatio(this.renderer.getPixelRatio()),this.composer.setSize(e.x,e.y),this.hologramPass.uniforms.uResolution.value.copy(this.drawingBufferSize);let t=this.renderer.getPixelRatio();this.dustUniforms.uPixelRatio.value=t,this.sparkUniforms.uPixelRatio.value=t,this.globeUniforms.uPixelRatio.value=t,this.bokeh&&(this.bokehUniforms.uPixelRatio.value=t)}setState(i){i!==this.state&&(this.state=i,this.stateText.set(og[i],this.elapsed),this.glitch=Math.max(this.glitch,.5),this.aberrationKick=Math.max(this.aberrationKick,.6),this.spawnShockwave(.3),i!=="speaking"&&(this.silentSpeech=0),this.log(`CORE > ${sg[i]}`))}getState(){return this.state}pulse(){this.spawnShockwave(.75),this.spawnSparks(26,this.lastFrame),this.glitch=Math.max(this.glitch,.35),this.aberrationKick=1,this.flash=1}triggerPulse(){this.pulse()}tap(){this.spawnSparksAt(this.pointerLocal.x,this.pointerLocal.y,10,.9),this.glitch=Math.max(this.glitch,.12),this.aberrationKick=Math.max(this.aberrationKick,.35)}keystroke(){this.typing=Math.min(1,this.typing+.2),this.spawnSparks(1,null)}signal(i,e){let t=rg[i]??rg.info;this.spawnShockwave(t.wave),this.spawnSparks(t.sparks,this.lastFrame),this.glitch=Math.max(this.glitch,t.glitch),this.aberrationKick=Math.max(this.aberrationKick,Math.min(1,t.glitch*1.5)),this.flash=Math.max(this.flash,t.flash),this.burst=Math.max(this.burst,t.burst),this.alertMix=Math.max(this.alertMix,t.alert),this.log(e??t.label)}log(i){let e=i.replace(/\s+/g," ").trim().toUpperCase().slice(0,48);if(!e)return;this.logLines.push({id:++this.logCounter,stamp:Ah(new Date),text:e,bornAt:this.elapsed}),this.logLines.length>YS&&this.logLines.shift();let t=this.panels.find(n=>n.id==="log");t&&(t.flash=1)}setStatus(i,e){if(!e){this.statuses.delete(i);return}this.statuses.set(i,{label:e.label.trim().toUpperCase().slice(0,12),value:e.value.trim().toUpperCase().slice(0,16),hot:e.hot===!0})}focusPanel(i){i!==null&&!this.panels.some(e=>e.id===i)||i!==this.focusedPanel&&(this.focusedPanel=i,this.glitch=Math.max(this.glitch,.15),this.spawnShockwave(.18))}setAudioLevels(i,e,t){this.externalLevel=bi(i*.4+e*.45+t*.15),this.externalLevelAt=this.elapsed}onResize(i,e){i<=0||e<=0||(this.computeFit(!0),this.syncComposerSize())}setPalettePreset(i){this.config.palettePreset=i,this.config.color=dl(i),this.applyColors()}setColors(i){this.config.color={...this.config.color,...i},this.applyColors()}setIntensity(i){this.config.intensity=Math.max(0,i)}setReactivity(i){this.config.reactivity=Math.max(0,i)}setRotationSpeed(i){this.config.rotationSpeed=Math.max(0,i)}setParallax(i){this.config.parallax=Math.max(0,i)}setQuality(i){if(i===this.config.quality)return;this.config.quality=i,this.createParticles(),this.renderer.setPixelRatio(this.renderScale());let e=this.msaaSamples();for(let t of[this.composer.renderTarget1,this.composer.renderTarget2])t.samples=e,t.dispose();this.syncComposerSize()}renderScale(){let i=typeof window>"u"?1:window.devicePixelRatio||1;return this.config.quality==="high"?Math.min(2,Math.max(i,1.5)):this.config.quality==="medium"?Math.min(2,Math.max(i,1.25)):Math.min(i,1.5)}msaaSamples(){return this.config.quality==="low"?0:4}setBackdrop(i){this.config.backdrop=i,this.backdropMesh.visible=i}setLabels(i){this.config.labels=i,this.titleLabel.mesh.visible=i,this.telemetryLabel.mesh.visible=i,this.computeFit(!0)}setPanels(i){this.config.panels=i;for(let e of this.panels)e.mesh.visible=i;i||(this.focusedPanel=null,this.hoveredPanel=null,this.renderer.domElement.style.cursor=""),this.computeFit(!0)}setGrid(i){this.config.grid=i,this.gridMesh.visible=i}setDepth(i){this.config.depth=Oe.clamp(i,0,2)}setTitle(i){this.config.title=i.trim().toUpperCase().slice(0,24)||"J.A.R.V.I.S."}setScale(i){this.config.scale=Oe.clamp(i,.3,2.5)}getScale(){return this.config.scale}getConfig(){return{...this.config,color:{...this.config.color}}}getMesh(){return this.root}applyColors(){let i=this.config.color;this.colors.primary.value.set(i.primary),this.colors.secondary.value.set(i.secondary),this.colors.accent.value.set(i.accent),this.colors.alert.value.set(i.alert),this.colors.background.value.set(i.background),this.colors.backgroundGlow.value.set(i.backgroundGlow)}dispose(){if(this.disposed)return;this.disposed=!0,this.stopAnimation();for(let e of this.removeListeners)e();this.removeListeners.length=0,this.renderer.toneMapping=this.previousToneMapping,this.renderer.toneMappingExposure=this.previousToneMappingExposure,this.renderer.setPixelRatio(this.previousPixelRatio),this.camera.fov=this.previousCamera.fov,this.camera.position.copy(this.previousCamera.position),this.camera.quaternion.copy(this.previousCamera.quaternion),this.camera.updateProjectionMatrix(),this.scene.remove(this.root),this.renderer.domElement.style.cursor="";for(let e of this.panels)e.dispose();this.titleLabel.dispose(),this.telemetryLabel.dispose();let i=new Set;this.root.traverse(e=>{let t=e;t.geometry?.dispose();let n=t.material;Array.isArray(n)?n.forEach(s=>i.add(s)):n&&i.add(n)}),i.forEach(e=>e.dispose()),this.spectrumTexture.dispose(),this.composer.dispose(),this.renderPass.dispose(),this.bloomPass.dispose(),this.hologramPass.dispose(),this.outputPass.dispose()}};var lg=`
varying vec2 vUv;

void main() {
  vUv = uv;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`,cg=`
uniform vec3 uColor1;
uniform vec3 uColor2;
uniform vec3 uAccent;
uniform float uSeed;
uniform float uAnimation;
uniform float uInputVolume;
uniform float uOutputVolume;
uniform float uVoice;
uniform float uSpin;
uniform float uOpacity;
uniform float uPixelRatio;
varying vec2 vUv;

// 3D simplex noise: Ashima Arts and Stefan Gustavson (MIT), github.com/ashima/webgl-noise.
vec4 permute(vec4 x) { return mod(((x * 34.0) + 1.0) * x, 289.0); }
vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }

float snoise(vec3 v) {
  const vec2 C = vec2(1.0 / 6.0, 1.0 / 3.0);
  const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
  vec3 i = floor(v + dot(v, C.yyy));
  vec3 x0 = v - i + dot(i, C.xxx);
  vec3 g = step(x0.yzx, x0.xyz);
  vec3 l = 1.0 - g;
  vec3 i1 = min(g.xyz, l.zxy);
  vec3 i2 = max(g.xyz, l.zxy);
  vec3 x1 = x0 - i1 + C.xxx;
  vec3 x2 = x0 - i2 + C.yyy;
  vec3 x3 = x0 - D.yyy;
  i = mod(i, 289.0);
  vec4 p = permute(permute(permute(
    i.z + vec4(0.0, i1.z, i2.z, 1.0))
    + i.y + vec4(0.0, i1.y, i2.y, 1.0))
    + i.x + vec4(0.0, i1.x, i2.x, 1.0));
  vec3 ns = (1.0 / 7.0) * D.wyz - D.xzx;
  vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
  vec4 x_ = floor(j * ns.z);
  vec4 y_ = floor(j - 7.0 * x_);
  vec4 x = x_ * ns.x + ns.yyyy;
  vec4 y = y_ * ns.x + ns.yyyy;
  vec4 h = 1.0 - abs(x) - abs(y);
  vec4 b0 = vec4(x.xy, y.xy);
  vec4 b1 = vec4(x.zw, y.zw);
  vec4 s0 = floor(b0) * 2.0 + 1.0;
  vec4 s1 = floor(b1) * 2.0 + 1.0;
  vec4 sh = -step(h, vec4(0.0));
  vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
  vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;
  vec3 p0 = vec3(a0.xy, h.x);
  vec3 p1 = vec3(a0.zw, h.y);
  vec3 p2 = vec3(a1.xy, h.z);
  vec3 p3 = vec3(a1.zw, h.w);
  vec4 norm = taylorInvSqrt(vec4(dot(p0, p0), dot(p1, p1), dot(p2, p2), dot(p3, p3)));
  p0 *= norm.x;
  p1 *= norm.y;
  p2 *= norm.z;
  p3 *= norm.w;
  vec4 m = max(0.6 - vec4(dot(x0, x0), dot(x1, x1), dot(x2, x2), dot(x3, x3)), 0.0);
  m = m * m;
  return 42.0 * dot(m * m, vec4(dot(p0, x0), dot(p1, x1), dot(p2, x2), dot(p3, x3)));
}

// Hash without sine: Dave Hoskins (MIT), shadertoy.com/view/4djSRW.
float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

void main() {
  // The disc swells a little with the microphone (and a kick).
  vec2 p = (vUv * 2.0 - 1.0) / (0.95 + 0.05 * uInputVolume);
  float r = length(p);
  float aa = fwidth(r) * 1.5;
  float mask = 1.0 - smoothstep(1.0 - aa, 1.0, r);
  if (mask <= 0.0) discard;

  // A sphere: the colour sits on its surface, as through a lens, crowding toward the rim.
  float z = sqrt(max(0.0, 1.0 - r * r));
  vec3 n = vec3(p, z);
  float turn = uAnimation * 0.1;
  vec2 q = mat2(cos(turn), -sin(turn), sin(turn), cos(turn)) * p * 1.7 / (1.0 + z) + uSeed;

  // A couple of big, soft shapes that flow: one field bent by another, harder as it speaks.
  float t = uAnimation * 0.25;
  vec2 w = vec2(snoise(vec3(q * 0.55, t)), snoise(vec3(q * 0.55 + vec2(7.3, 1.9), t + 2.7)));
  float tone = snoise(vec3(q * 0.5 + (mix(0.25, 0.55, uOutputVolume) + 0.3 * uVoice) * w, t * 1.2 + 4.0)) * 0.5 + 0.5;
  float mixer = snoise(vec3(q * 0.45 - w * 0.4 + 3.1, t * 0.8 + 9.0)) * 0.5 + 0.5;

  // Mostly hue, as in ElevenLabs' orbs: big soft blends of the darker colour, the lighter one and
  // the accent; broad, gentle folds below and a little pale light on top.
  bool swap = dot(uColor1, vec3(0.2126, 0.7152, 0.0722)) > dot(uColor2, vec3(0.2126, 0.7152, 0.0722));
  vec3 darker = swap ? uColor2 : uColor1;
  vec3 lighter = swap ? uColor1 : uColor2;
  vec3 base = mix(darker, lighter, smoothstep(0.05, 0.95, mixer));
  base = mix(base, uAccent, smoothstep(-0.25, 0.55, w.y) * 0.85);
  vec3 deep = mix(darker, darker * darker, 0.5) * 0.8;
  vec3 pale = mix(lighter, vec3(1.0), 0.4);
  vec3 color = mix(deep, base, smoothstep(0.0, 0.65, tone));
  color = mix(color, pale, smoothstep(0.72, 1.0, tone) * 0.45);

  // Lit from above and to the right, with a soft sheen; on the shadow side the rim catches a
  // cool sky light, lavender-blue, as on ElevenLabs' orbs.
  vec3 sun = normalize(vec3(0.45, 0.55, 0.7));
  float light = max(dot(n, sun), 0.0);
  color *= 0.68 + 0.42 * light;
  color += pale * pow(max(dot(reflect(-sun, n), vec3(0.0, 0.0, 1.0)), 0.0), 6.0) * 0.12;
  vec3 sky = vec3(0.55, 0.62, 1.0);
  color = mix(color, mix(pale, sky, 0.6), pow(1.0 - z, 2.5) * mix(0.05, 0.35, smoothstep(0.2, -0.8, dot(n.xy, sun.xy))));
  color *= 1.0 + 0.06 * uInputVolume;

  // With the voice, a bright crescent, white going sky-blue, sweeps round inside the rim, its edge wavering.
  float band = snoise(vec3(p * 0.9, uSpin * 0.4)) * 0.5 + 0.5;
  float arc = cos(atan(p.y, p.x) - uSpin) * 0.5 + 0.5;
  float ring = smoothstep(0.35, mix(0.55, 0.85, band), r) * (1.0 - smoothstep(mix(0.7, 0.95, band), 1.0, r));
  float glint = pow(arc * ring * min(uVoice * 4.0, 1.0), 5.0);
  color += mix(sky, vec3(1.0), glint) * glint * 0.5;

  // Graded like a photo: richer colour, a touch more contrast.
  color = max(mix(vec3(dot(color, vec3(0.2126, 0.7152, 0.0722))), color, 1.15), 0.0);
  gl_FragColor = vec4(color, mask * uOpacity);
  #include <colorspace_fragment>
  gl_FragColor.rgb = clamp((gl_FragColor.rgb - 0.5) * 1.06 + 0.5, 0.0, 1.0);

  // Film grain, one CSS pixel a grain, on the colour as it's shown.
  gl_FragColor.rgb += (hash12(floor(gl_FragCoord.xy / uPixelRatio)) - 0.5) * 0.07;
}
`;var yl={eleven:["#cadcfc","#a0b9d1"],sand:["#f6e7d8","#e0cfc2"],silver:["#e5e7eb","#9ca3af"],ocean:["#1e6fd9","#7cc4ff"],sunset:["#f97316","#fcd34d"],mint:["#10b981","#a7f3d0"],violet:["#7c3aed","#c4b5fd"],rose:["#e11d48","#fda4af"]},ZS=.66,KS=.92,Ph=i=>Math.min(1,Math.max(0,i));function hg([i,e]){let t=c=>new L(c).convertLinearToSRGB().getHSL({h:0,s:0,l:0}),[n,s]=[t(i),t(e)],{h:r,s:o,l:a}=n.s>=s.s?n:s,l=(KS-r+1.5)%1-.5;return`#${new L().setHSL(r+Math.sign(l)*Math.min(Math.abs(l),.1*o),Math.min(1,o*1.1),a).convertSRGBToLinear().getHexString()}`}function jS(i,e,t){let[n,s]=i==="idle"?[0,.3]:i==="listening"?[.25+.75*t,.45]:i==="speaking"?[.65+Math.sin(e*4.8)*.22,.45+.55*t]:[.38+.07*Math.sin(e*.7)+.05*Math.sin(e*2.1)*Math.sin(e*.37+1.2),.48+.12*Math.sin(e*1.05+.6)];return[Ph(n),Ph(s)]}function $S(i){let e=Math.floor(i.length/4);if(!e)return 0;let t=0;for(let n=0;n<e;n++)t+=i[n]??0;return Ph(t/e/255*1.5)}function ug(i,e,t){let n=e*Math.min(t,1-t),s=r=>{let o=(r+i/30)%12;return Math.round(255*(t-n*Math.max(-1,Math.min(o-3,9-o,1)))).toString(16).padStart(2,"0")};return`#${s(0)}${s(8)}${s(4)}`}function dg(i=Math.random){let e=Math.floor(i()*360);return[ug(e,.75,.5),ug((e+30)%360,.85,.78)]}function JS([i,e],t){return{uColor1:{value:new L(i)},uColor2:{value:new L(e)},uAccent:{value:new L(t)},uSeed:{value:Math.random()*50},uAnimation:{value:0},uInputVolume:{value:0},uOutputVolume:{value:0},uOpacity:{value:0},uVoice:{value:0},uSpin:{value:0},uPixelRatio:{value:1}}}var fg=class{scene;camera;renderer;mesh;material;config;audio;state="idle";accent;targets=[new L,new L,new L];uniforms;frameId=null;disposed=!1;input=0;output=0;voice=0;level=0;speed=.1;last=0;constructor(i,e,t,n={}){this.scene=i,this.camera=e,this.renderer=t,this.audio=n.audio;let s=n.palettePreset??"eleven";this.config={palettePreset:s,colors:[...n.colors??yl[s]],fill:n.fill??ZS},this.accent=hg(this.config.colors),this.uniforms=JS(this.config.colors,this.accent),this.material=new ve({uniforms:this.uniforms,vertexShader:lg,fragmentShader:cg,transparent:!0,depthWrite:!1}),this.mesh=new Xe(new Tt(2,2),this.material),this.scene.add(this.mesh),this.start()}start(){if(typeof requestAnimationFrame>"u")return;let i=_i(),e=t=>{this.disposed||(this.frameId=requestAnimationFrame(e),i(t)&&(this.update(t),this.renderer.render(this.scene,this.camera)))};this.frameId=requestAnimationFrame(e)}fit(){let i=(this.camera.position.length()||1)*Math.tan(Oe.degToRad(this.camera.fov/2));this.mesh.scale.setScalar(this.config.fill*i*Math.min(1,this.camera.aspect||1)),this.mesh.quaternion.copy(this.camera.quaternion)}update(i){let e=this.last?Math.min(.1,(i-this.last)/1e3):0;this.last=i;let t=i/1e3,n=this.uniforms;this.fit();let s=this.audio?$S(this.audio.getFrequencyData()):0;s<.01&&this.state==="speaking"&&(s=.3+.2*Math.sin(t*9)),this.level+=(s-this.level)*(s>this.level?.5:.12),n.uOpacity.value=Math.min(1,n.uOpacity.value+e*2);let[r,o]=jS(this.state,t,this.level);this.input+=(r-this.input)*.2,this.output+=(o-this.output)*.2;let a=this.state==="speaking"||this.state==="listening";this.voice+=((a?this.level:0)-this.voice)*.15,this.speed+=(.12+1.2*this.output**2+.8*this.voice-this.speed)*.12,n.uAnimation.value+=e*this.speed,n.uSpin.value+=e*(.6+2.4*this.voice),n.uVoice.value=this.voice,n.uInputVolume.value=this.input,n.uOutputVolume.value=this.output,n.uPixelRatio.value=this.renderer.getPixelRatio();let[l,c]=this.config.colors;n.uColor1.value.lerp(this.targets[0].set(l),.08),n.uColor2.value.lerp(this.targets[1].set(c),.08),n.uAccent.value.lerp(this.targets[2].set(this.accent),.08)}setState(i){this.state=i}setColors(i){this.config.colors=[i[0],i[1]],this.accent=hg(this.config.colors)}setPalettePreset(i){this.config.palettePreset=i,this.setColors(yl[i])}setFill(i){this.config.fill=Math.min(1,Math.max(.05,i))}getConfig(){return{...this.config,colors:[...this.config.colors]}}getMesh(){return this.mesh}dispose(){this.disposed||(this.disposed=!0,this.frameId!==null&&cancelAnimationFrame(this.frameId),this.frameId=null,this.scene.remove(this.mesh),this.mesh.geometry.dispose(),this.material.dispose())}};var pg=class{instance;files;currentFileIndex=0;frequencyData;analyser=null;audioContext=null;streamSource=null;ownsStream=!1;sourceNode=null;highpassFilter=null;isHighpassEnabled=!1;highpassDefaults={frequency:1200,q:.85};lowpassFilters=[];maxLowpassStages=3;isLowpassEnabled=!1;lowpassDefaults={frequency:220,q:.85};constructor(i=[],e){this.files=i;let t=i[this.currentFileIndex];this.instance=new Audio(t||void 0),this.instance.preload=e?.preload||"auto",this.instance.crossOrigin="anonymous",this.frequencyData=new Uint8Array,e?.autoInitialize!==!1&&this.initialize()}initialize(){if(!(!this.instance||this.analyser))try{let i=new(window.AudioContext||window.webkitAudioContext);this.audioContext=i;let e=i.createMediaElementSource(this.instance),t=i.createAnalyser();this.sourceNode=e,this.analyser=t,t.fftSize=2048,t.smoothingTimeConstant=.35,t.minDecibels=-90,t.maxDecibels=-10,this.ensureHighpassFilter(),this.ensureLowpassFilters(),this.rebuildAudioGraph(),this.frequencyData=new Uint8Array(t.frequencyBinCount)}catch(i){nt.warn("Failed to initialize Web Audio API:",i)}}ensureHighpassFilter(){if(!this.audioContext||this.highpassFilter)return;let i=this.audioContext.createBiquadFilter();i.type="highpass",i.frequency.value=this.highpassDefaults.frequency,i.Q.value=this.highpassDefaults.q,this.highpassFilter=i}ensureLowpassFilters(){if(this.audioContext&&this.lowpassFilters.length!==this.maxLowpassStages)for(;this.lowpassFilters.length<this.maxLowpassStages;){let i=this.audioContext.createBiquadFilter();i.type="lowpass",i.frequency.value=this.lowpassDefaults.frequency,i.Q.value=this.lowpassDefaults.q,this.lowpassFilters.push(i)}}rebuildAudioGraph(){if(!this.audioContext||!this.analyser||!this.sourceNode)return;try{this.sourceNode.disconnect()}catch{}if(this.highpassFilter)try{this.highpassFilter.disconnect()}catch{}this.lowpassFilters.forEach(e=>{try{e.disconnect()}catch{}});try{this.analyser.disconnect()}catch{}let i=this.sourceNode;this.isHighpassEnabled&&this.highpassFilter&&(i.connect(this.highpassFilter),i=this.highpassFilter),this.isLowpassEnabled&&this.lowpassFilters.length>0&&this.lowpassFilters.forEach(e=>{i.connect(e),i=e}),i.connect(this.analyser),i.connect(this.audioContext.destination)}async play(){if(this.instance){if(this.analyser||this.initialize(),this.audioContext?.state==="suspended")try{await this.audioContext.resume()}catch(i){nt.warn("Failed to resume AudioContext:",i)}try{await this.instance.play()}catch(i){nt.warn("Audio playback failed:",i)}}}pause(){this.instance?.pause()}stop(){this.instance&&(this.instance.pause(),this.instance.currentTime=0)}next(){this.currentFileIndex=(this.currentFileIndex+1)%this.files.length;let i=this.files[this.currentFileIndex];i&&(this.loadAudioSource(i),this.play())}previous(){this.currentFileIndex=this.currentFileIndex===0?this.files.length-1:this.currentFileIndex-1;let i=this.files[this.currentFileIndex];i&&(this.loadAudioSource(i),this.play())}loadAudioSource(i){this.instance&&(this.instance.src=i)}async loadAudio(i){try{let e=new Blob([i],{type:"audio/mpeg"}),t=URL.createObjectURL(e);this.loadAudioSource(t),this.analyser||this.initialize(),(this.highpassFilter&&this.isHighpassEnabled||this.lowpassFilters.length>0&&this.isLowpassEnabled)&&this.rebuildAudioGraph()}catch(e){throw nt.error("Failed to load audio from ArrayBuffer:",e),e}}loadAudioFromBase64(i){try{let e=atob(i),t=new Array(e.length);for(let o=0;o<e.length;o++)t[o]=e.charCodeAt(o);let n=new Uint8Array(t),s=new Blob([n],{type:"audio/mp3"}),r=URL.createObjectURL(s);this.loadAudioSource(r)}catch(e){nt.error("Failed to load audio from base64:",e)}}getFrequencyData(){return this.analyser&&this.analyser.getByteFrequencyData(this.frequencyData),this.frequencyData}getAnalyser(){return this.analyser}getAudioContext(){return this.audioContext}getAudioElement(){return this.instance}setVolume(i){this.instance&&(this.instance.volume=Math.max(0,Math.min(1,i)))}getVolume(){return this.instance?.volume||0}async loadAudioFile(i){return new Promise((e,t)=>{if(!i||!i.type.startsWith("audio/")){t(new Error("Invalid audio file"));return}let n=URL.createObjectURL(i);this.loadAudioSource(n),this.instance.addEventListener("loadeddata",()=>{e()},{once:!0}),this.instance.addEventListener("error",()=>{URL.revokeObjectURL(n),t(new Error("Failed to load audio file"))},{once:!0})})}getCurrentTime(){return this.instance?.currentTime||0}setCurrentTime(i){this.instance&&(this.instance.currentTime=Math.max(0,Math.min(i,this.getDuration())))}getDuration(){return this.instance?.duration||0}formatTime(i){return isNaN(i)||!isFinite(i)?"0:00":`${Math.floor(i/60)}:${Math.floor(i%60).toString().padStart(2,"0")}`}isPlaying(){return this.instance?!this.instance.paused:!1}async togglePlayPause(){this.isPlaying()?this.pause():await this.play()}async connectMediaStream(i,e){if(!this.audioContext){let t=window.AudioContext||window.webkitAudioContext;this.audioContext=new t}this.audioContext&&this.audioContext.state==="suspended"&&await this.audioContext.resume(),this.streamSource&&this.streamSource.disconnect(),!this.analyser&&this.audioContext&&(this.analyser=this.audioContext.createAnalyser(),this.analyser.fftSize=2048,this.analyser.smoothingTimeConstant=.35,this.analyser.minDecibels=-90,this.analyser.maxDecibels=-10,this.frequencyData=new Uint8Array(this.analyser.frequencyBinCount)),this.audioContext&&this.analyser&&(this.streamSource=this.audioContext.createMediaStreamSource(i),this.streamSource.connect(this.analyser),this.ownsStream=e?.owned??!1)}disconnectMediaStream(){this.streamSource&&(this.streamSource.disconnect(),this.streamSource=null),this.ownsStream=!1}isStreamConnected(){return this.streamSource!==null}async startMicrophoneListening(){try{let i=await navigator.mediaDevices.getUserMedia({audio:{echoCancellation:!0,noiseSuppression:!0,autoGainControl:!0}});await this.connectMediaStream(i,{owned:!0})}catch(i){throw nt.error("Failed to access microphone:",i),i}}stopMicrophoneListening(){this.ownsStream&&this.streamSource?.mediaStream&&this.streamSource.mediaStream.getTracks().forEach(i=>i.stop()),this.disconnectMediaStream()}enableHighpassFilter(i){i?.frequency&&(this.highpassDefaults.frequency=i.frequency),i?.q&&(this.highpassDefaults.q=i.q),(!this.analyser||!this.audioContext||!this.sourceNode)&&this.initialize(),this.ensureHighpassFilter(),this.highpassFilter&&(this.highpassFilter.frequency.value=this.highpassDefaults.frequency,this.highpassFilter.Q.value=this.highpassDefaults.q),this.isHighpassEnabled=!0,this.rebuildAudioGraph()}disableHighpassFilter(){this.isHighpassEnabled&&(this.isHighpassEnabled=!1,this.rebuildAudioGraph())}enableLowpassFilter(i){if(i?.frequency&&(this.lowpassDefaults.frequency=i.frequency),i?.q&&(this.lowpassDefaults.q=i.q),(!this.analyser||!this.audioContext||!this.sourceNode)&&this.initialize(),this.ensureLowpassFilters(),this.lowpassFilters.length>0){let e=this.lowpassDefaults.frequency,t=this.lowpassDefaults.q;this.lowpassFilters.forEach((n,s)=>{let r=Math.max(10,e*Math.pow(.6,s)),o=t+s*.35;n.frequency.value=r,n.Q.value=o})}this.isLowpassEnabled=!0,this.rebuildAudioGraph()}disableLowpassFilter(){this.isLowpassEnabled&&(this.isLowpassEnabled=!1,this.rebuildAudioGraph())}dispose(){this.pause(),this.stopMicrophoneListening();try{this.sourceNode?.disconnect()}catch{}try{this.analyser?.disconnect()}catch{}try{this.highpassFilter?.disconnect()}catch{}this.lowpassFilters.forEach(i=>{try{i.disconnect()}catch{}}),this.analyser=null,this.highpassFilter=null,this.lowpassFilters=[],this.sourceNode=null,this.isHighpassEnabled=!1,this.isLowpassEnabled=!1,this.audioContext&&(this.audioContext.close().catch(()=>{}),this.audioContext=null)}};var Ih=class{canvas;config;scene;blobXyz=null;blackHole=null;particlesFace=null;eyeIris=null;jarvis=null;eleven=null;audio;currentState="idle";resizeObserver=null;tickHandle=null;lastTickTime=0;currentRenderer="blob-xyz";sceneControlsInitiallyEnabled=!1;constructor(i,e){this.canvas=i,this.config=e??{},this.audio=new pg(e?.audio?.files??[]),this.scene=new Zd(i,e?.scene),this.sceneControlsInitiallyEnabled=this.scene.controls?.enabled??!1,this.initRenderer(),this.setupResizeHandling(),this.scene.onContextChange({onLost:()=>{this.stopTicking(),this.disposeActiveRenderer()},onRestored:()=>{this.initRenderer(),this.startTicking()}}),this.startTicking()}startTicking(){if(this.tickHandle!==null||typeof requestAnimationFrame>"u")return;this.lastTickTime=0;let i=_i(),e=t=>{if(this.tickHandle=requestAnimationFrame(e),!i(t))return;let n=this.lastTickTime===0?0:Math.min((t-this.lastTickTime)/1e3,.05);this.lastTickTime=t,this.scene.update(n)};this.tickHandle=requestAnimationFrame(e)}stopTicking(){this.tickHandle!==null&&(cancelAnimationFrame(this.tickHandle),this.tickHandle=null)}disposeActiveRenderer(){this.blobXyz?.dispose(),this.blackHole?.dispose(),this.particlesFace?.dispose(),this.eyeIris?.dispose(),this.jarvis?.dispose(),this.eleven?.dispose(),this.blobXyz=null,this.blackHole=null,this.particlesFace=null,this.eyeIris=null,this.jarvis=null,this.eleven=null}initRenderer(){let i=this.config.renderer??"blob-xyz";i==="blob-xyz"?(this.currentRenderer="blob-xyz",this.initBlobXyzRenderer()):i==="black-hole"?(this.currentRenderer="black-hole",this.initBlackHoleRenderer()):i==="particles-face"?(this.currentRenderer="particles-face",this.initParticlesFaceRenderer()):i==="eye-iris"?(this.currentRenderer="eye-iris",this.initEyeIrisRenderer()):i==="jarvis"?(this.currentRenderer="jarvis",this.initJarvisRenderer()):i==="eleven"?(this.currentRenderer="eleven",this.initElevenRenderer()):(nt.warn(`Renderer type "${i}" not supported, falling back to blob-xyz`),this.currentRenderer="blob-xyz",this.initBlobXyzRenderer()),this.updateSceneControlsForRenderer()}updateSceneControlsForRenderer(){this.scene.controls&&(this.scene.controls.enabled=this.sceneControlsInitiallyEnabled&&!["eye-iris","jarvis","eleven"].includes(this.currentRenderer))}initBlobXyzRenderer(){let i=this.config.blob??{};if(this.blobXyz=new Up({scene:this.scene.scene,camera:this.scene.camera,renderer:this.scene.renderer,audio:this.audio,skin:i.skin,resolution:i.resolution,spikes:i.spikes,time:i.time,rotation:i.rotation,colors:i.colors,shininess:i.shininess,wireframe:i.wireframe,cursorFollow:i.cursorFollow,displacementWorker:i.displacementWorker}),this.scene.scene.add(this.blobXyz.getMesh()),i.position&&this.blobXyz.position.set(i.position.x,i.position.y),i.amplitude){let{x:e,y:t,z:n}=i.amplitude;this.blobXyz.setAmplitude(e,t,n)}if(i.touch){let{strength:e,duration:t,maxPoints:n}=i.touch;e!==void 0&&this.blobXyz.setTouchStrength(e),t!==void 0&&this.blobXyz.setTouchDuration(t),n!==void 0&&this.blobXyz.setMaxTouchPoints(n)}i.transition?.speed!==void 0&&this.blobXyz.setTransitionSpeed(i.transition.speed),this.applyInteractionConfig()}applyInteractionConfig(){let i=this.config.interaction;i?.click?.enabled??!0?this.blobXyz?.enableClickInteraction():this.blobXyz?.disableClickInteraction(),i?.hover?.cursorStyle&&(this.canvas.style.cursor=i.hover.cursorStyle);let e=i?.drag?.enabled;e!==void 0&&this.scene.controls&&(this.scene.controls.enabled=e)}initBlackHoleRenderer(){let i=this.config.blackHole??{};this.blackHole=new Xp(this.scene.scene,this.scene.camera,this.scene.renderer,{colorScheme:i.colorScheme,core:i.core,disk:i.disk,colors:i.colors,stars:i.stars,animation:i.animation,effects:i.effects,audioEffects:i.audioEffects,scale:i.scale})}initParticlesFaceRenderer(){let i=this.config.particlesFace??{};this.particlesFace=new $p({scene:this.scene.scene,camera:this.scene.camera,renderer:this.scene.renderer,audio:this.audio,...i})}initEyeIrisRenderer(){let i=this.config.eyeIris??{};this.eyeIris=new em(this.scene.scene,this.scene.camera,this.scene.renderer,{...i,audio:this.audio})}initJarvisRenderer(){this.jarvis=new ag(this.scene.scene,this.scene.camera,this.scene.renderer,{...this.config.jarvis??{},audio:this.audio}),this.jarvis.setState(this.currentState)}initElevenRenderer(){this.eleven=new fg(this.scene.scene,this.scene.camera,this.scene.renderer,{...this.config.eleven??{},audio:this.audio}),this.eleven.setState(this.currentState)}setupResizeHandling(){this.resizeObserver=new ResizeObserver(i=>{for(let e of i){let{width:t,height:n}=e.contentRect;t>0&&n>0&&(this.scene.resize(t,n),this.currentRenderer==="blob-xyz"&&this.blobXyz?.position.refresh(),this.blackHole?.onResize(t,n),this.jarvis?.onResize(t,n))}}),this.resizeObserver.observe(this.canvas)}setState(i){if(this.currentState===i)return;let e=this.currentState;if(this.currentState=i,this.currentRenderer==="blob-xyz"&&this.blobXyz)switch(this.blobXyz.isListening=i==="listening",e==="thinking"&&i!=="thinking"&&this.blobXyz.stopThinking(),i){case"listening":break;case"thinking":this.blobXyz.startThinking()}this.currentRenderer==="black-hole"&&this.blackHole&&this.blackHole.setState(i),this.currentRenderer==="particles-face"&&this.particlesFace&&this.particlesFace.setState(i),this.currentRenderer==="eye-iris"&&this.eyeIris&&this.eyeIris.setState(i),this.currentRenderer==="jarvis"&&this.jarvis&&this.jarvis.setState(i),this.eleven?.setState(i),nt.debug(`Avatar state changed: ${e} \u2192 ${i}`)}getState(){return this.currentState}getRendererType(){return this.currentRenderer}switchRenderer(i){if(this.currentRenderer===i){nt.debug(`Already using ${i} renderer`);return}nt.info(`Switching renderer from ${this.currentRenderer} to ${i}`);let e=this.currentState;this.disposeActiveRenderer(),this.currentRenderer=i,i==="blob-xyz"?this.initBlobXyzRenderer():i==="black-hole"?this.initBlackHoleRenderer():i==="particles-face"?this.initParticlesFaceRenderer():i==="eye-iris"?this.initEyeIrisRenderer():i==="jarvis"?this.initJarvisRenderer():i==="eleven"&&this.initElevenRenderer(),this.updateSceneControlsForRenderer(),this.currentState="idle",this.setState(e),nt.info(`Renderer switched to ${i}`)}getBlob(){return this.blobXyz}getBlackHole(){return this.blackHole}getParticlesFace(){return this.particlesFace}getEyeIris(){return this.eyeIris}getJarvis(){return this.jarvis}getEleven(){return this.eleven}getAudio(){return this.audio}getScene(){return this.scene}setColors(i,e,t){this.blobXyz?.setColors(i,e,t)}setSkin(i){this.blobXyz?.setSkin(i)}setScale(i){this.blobXyz?.setScale(i)}setSpikes(i,e,t){this.blobXyz?.setSpikes(i,e,t)}setPosition(i,e){this.blobXyz?.position.set(i,e)}setRotation(i,e,t){this.blobXyz?.setRotation(i,e,t)}setShininess(i){this.blobXyz?.setShininess(i)}setWireframe(i){this.blobXyz?.setWireframe(i)}setOpacity(i){this.blobXyz?.setOpacity(i)}randomize(){if(this.currentRenderer==="blob-xyz")this.blobXyz?.setRandomBlob();else if(this.currentRenderer==="black-hole"){let i=["classic","fire","ice","nebula","void"],e=i[Math.floor(Math.random()*i.length)];this.blackHole?.setColorScheme(e)}else if(this.currentRenderer==="particles-face"){let i=Math.floor(Math.random()*360),e=`hsl(${i}, 80%, 75%)`,t=`hsl(${(i+60+Math.floor(Math.random()*120))%360}, 70%, 60%)`;this.particlesFace?.setColor(e),this.particlesFace?.setSecondaryColor(t)}else if(this.currentRenderer==="eye-iris"){let i=["light-brown","hazel","blue-grey","green-blue"],e=i[Math.floor(Math.random()*i.length)];this.eyeIris?.setPalettePreset(e),this.eyeIris?.setFiberDensity(Oe.randFloat(90,160)),this.eyeIris?.setRadialStreakStrength(Oe.randFloat(.4,1)),this.eyeIris?.setCollaretteStrength(Oe.randFloat(.3,.9)),this.eyeIris?.setLimbalIntensity(Oe.randFloat(.5,1))}else if(this.currentRenderer==="jarvis"){let i=["holo-cyan","neon-violet","arc-white","alert-amber"];this.jarvis?.setPalettePreset(i[Math.floor(Math.random()*i.length)])}else if(this.currentRenderer==="eleven"){let i=Object.keys(yl);Math.random()<.5?this.eleven?.setPalettePreset(i[Math.floor(Math.random()*i.length)]??"eleven"):this.eleven?.setColors(dg())}}onConversationToggle(i){this.blobXyz&&(this.blobXyz.onConversationToggle=i)}onDoubleClick(i){this.blobXyz&&(this.blobXyz.onDoubleClick=i),this.jarvis&&(this.jarvis.onDoubleClick=i)}async connectMediaStream(i){await this.audio.connectMediaStream(i)}disconnectMediaStream(){this.audio.disconnectMediaStream()}exportGLTF(){this.currentRenderer==="blob-xyz"?this.blobXyz?.exportGLTF():this.currentRenderer==="black-hole"&&nt.warn("GLTF export not supported for black-hole renderer")}dispose(){this.stopTicking(),this.resizeObserver?.disconnect(),this.resizeObserver=null,this.disposeActiveRenderer(),this.audio.dispose(),this.scene.dispose()}};var QS={skin:"radial",colors:{x:"#ff0066",y:"#00ff66",z:"#6600ff"},scale:3.2,spikes:{x:3.1,y:3.6,z:2.8},amplitude:{x:.95,y:1,z:.88},time:{x:1,y:1,z:1},rotation:{x:.002,y:.003,z:.001},orientation:{x:0,y:0,z:0},breathing:.035,shininess:50,lightIntensity:0,opacity:1,wireframe:!1,resolution:180},eb={skin:"banded",scale:3.2,spikes:{x:1.2,y:1,z:.95},amplitude:{x:3.6,y:1.3,z:.9},time:{x:7.3,y:.1,z:6.5},rotation:{x:.003,y:.002,z:.004},orientation:{x:22,y:260,z:260},breathing:.025,shininess:176,lightIntensity:1.6,opacity:.15,wireframe:!0,resolution:200},et=(i,e,t,n={})=>({...eb,colors:{x:i,y:e,z:t},...n}),Kt={opacity:1,wireframe:!1},Kn=i=>({spikes:{x:i,y:i*.9,z:i*1.1},amplitude:{x:1.8,y:1.8,z:1.8},time:{x:3,y:2,z:3}}),Dh={kwami:QS,"cotton-candy":et("#ffb6c1","#87ceeb","#dda0dd"),aurora:et("#7cf5c8","#5b8cff","#c58bff"),ember:et("#ffb36b","#ff5e7e","#ffd86b"),glacier:et("#bfe9ff","#7fb2ff","#e6f7ff"),matcha:et("#b8e986","#6fcf97","#f2f7a1"),lavender:et("#c3b1e1","#9f86c0","#f1d1f5"),midnight:et("#6366f1","#0ea5e9","#a855f7"),opal:et("#ffb6c1","#87ceeb","#dda0dd",{skin:"iridescent",...Kt}),"soap-bubble":et("#ffb6c1","#87ceeb","#dda0dd",{skin:"iridescent"}),chromatic:et("#00f5d4","#9b5de5","#f15bb5",{skin:"spiral"}),chrome:et("#eef2ff","#6b7280","#ffffff",{skin:"chrome",...Kt}),"liquid-gold":et("#ffd27a","#a16207","#fff4d6",{skin:"chrome",...Kt}),cobalt:et("#a5b4fc","#1e1b4b","#e0e7ff",{skin:"metallic",...Kt}),"neon-plasma":et("#ff3cac","#784ba0","#2b86c5",{skin:"plasma"}),hologram:et("#7df9ff","#b388ff","#ff80ab",{skin:"hologram"}),gummy:et("#3ddc97","#0b6e4f","#c7f9cc",{skin:"jade",...Kt}),"pop-art":et("#00bbf9","#f15bb5","#fee440",{skin:"halftone"}),zebra:et("#f8fafc","#0f172a","#94a3b8",{skin:"striped",...Kt}),marble:et("#f5f5f4","#57534e","#d6b98c",{skin:"marble",...Kt}),terracotta:et("#e2725b","#8c3b2a","#f4c7a1",{skin:"clay",...Kt}),wax:et("#ffcf99","#ff7a59","#fff1d6",{skin:"subsurface",...Kt}),cartoon:et("#ff6b6b","#4d96ff","#ffd93d",{skin:"toon-matcap",...Kt}),"comic-ink":et("#fef08a","#111827","#f97316",{skin:"outlined",...Kt}),terraces:et("#2dd4bf","#155e75","#fde68a",{skin:"stepped",...Kt}),ghost:et("#e0f2fe","#38bdf8","#ffffff",{skin:"fresnel"}),thistle:et("#d8b4fe","#7e22ce","#f0abfc",Kn(5)),static:et("#7df9ff","#b388ff","#ff80ab",{skin:"hologram",...Kn(7)}),magma:et("#ff4d00","#7f1d1d","#ffd166",{skin:"plasma",...Kn(4)}),"sea-urchin":et("#6d28d9","#1e1b4b","#c4b5fd",{skin:"metallic",...Kt,...Kn(7)}),cactus:et("#4ade80","#14532d","#d9f99d",{skin:"jade",...Kt,...Kn(6)}),durian:et("#d9e021","#6b7a0f","#f7f3a1",{skin:"clay",...Kt,...Kn(6.5)}),"morning-star":et("#e5e7eb","#374151","#ffffff",{skin:"chrome",...Kt,...Kn(6)}),pufferfish:et("#fde047","#fb923c","#fef9c3",{skin:"toon-matcap",...Kt,...Kn(5)})},mg={tinta:{primary:"#fcd05b",secondary:"#8a6a1c",accent:"#fff6dc"},aurora:{primary:"#22d3ee",secondary:"#7c5cd6",accent:"#e6fffb"},oceano:{primary:"#38bdf8",secondary:"#1d4ed8",accent:"#e0f6ff"},atardecer:{primary:"#fb923c",secondary:"#be185d",accent:"#fff1e0"},esmeralda:{primary:"#34d399",secondary:"#3f7d14",accent:"#e8fff4"},violeta:{primary:"#a78bfa",secondary:"#a21caf",accent:"#f3edff"},fuego:{primary:"#f87171",secondary:"#b45309",accent:"#ffe9e0"},rosa:{primary:"#f472b6",secondary:"#9d4edd",accent:"#ffe8f4"},oro:{primary:"#fbbf24",secondary:"#92400e",accent:"#fff8db"},grafito:{primary:"#cbd5e1",secondary:"#475569",accent:"#ffffff"}},gg={eleven:["#cadcfc","#a0b9d1"],sand:["#f6e7d8","#e0cfc2"],silver:["#e5e7eb","#9ca3af"],ocean:["#1e6fd9","#7cc4ff"],sunset:["#f97316","#fcd34d"],mint:["#10b981","#a7f3d0"],violet:["#7c3aed","#c4b5fd"],rose:["#e11d48","#fda4af"]};var _l={fov:40,distance:14},vg={reactivity:1.45,spikeDensity:1.18},tb=.9,yg=8,ib=15,nb=3e3,_g=performance.now(),Mg=[],Sg=window.requestAnimationFrame.bind(window);window.requestAnimationFrame=i=>performance.now()-_g<nb?Sg(i):(Mg.push(i),0);nt.setLevel("warn");var sb=document.getElementById("kwami"),Fi=new Ih(sb,{renderer:"blob-xyz",scene:{enableControls:!1,enableShadows:!1,fov:_l.fov,cameraPosition:{x:0,y:0,z:_l.distance},background:{type:"transparent"}},jarvis:{backdrop:!1}}),ar="blob",dt=Dh.kwami,jn="idle",Ml=0,ps=0,Uh=Fi.getAudio();Uh.getAudioContext()?.close().catch(()=>{});var Lh=256,bg=i=>{let e=i.length;if(ps<=.004)return i.fill(0);let t=performance.now();for(let n=0;n<e;n++){let s=n/e,r=Math.exp(-((s-.12)**2)/.035)+.35*Math.exp(-((s-.42)**2)/.06),o=.82+.18*Math.sin(t*.011+n*.37);i[n]=Math.min(255,Math.round(255*ps*r*o))}return i},rb=new Uint8Array(Lh),ob={frequencyBinCount:Lh,fftSize:Lh*2,getByteFrequencyData:bg};Uh.getAnalyser=()=>ob;Uh.getFrequencyData=()=>bg(rb);function wg(){ps+=(Ml-ps)*(Ml>ps?.5:.12),ps<.002&&(ps=0);let i=Fi.getBlob();i&&jn==="thinking"&&!i.isThinking&&i.startThinking(),requestAnimationFrame(wg)}requestAnimationFrame(wg);function Tg(){let i=innerWidth,e=innerHeight;if(i<=0||e<=0)return;Fi.getScene().resize(i,e);let t=Fi.getBlob();if(t){let s=_l.fov/2*(Math.PI/180),r=Math.atan(tb*Math.tan(s)*Math.min(1,i/e)),{x:o,y:a,z:l}=dt.amplitude,c=Math.max(1.2,1+.14*Math.max(o,a,l));t.setScale(Math.min(dt.scale,_l.distance*Math.sin(r)/c))}let n=Fi.getJarvis();if(n){let s=Math.min(i,e)>=320;n.setQuality(Math.min(i,e)<300?"low":"medium"),n.setPanels(s),n.setLabels(s),n.setGrid(s)}}addEventListener("resize",Tg);function Eg(){let i=Fi.getBlob();if(i&&ar==="blob"){let e=Math.PI/180,{x:t,y:n,z:s}=dt.orientation;i.getMesh().rotation.set(t*e,n*e,s*e),i.setSkin(dt.skin),i.setColors(dt.colors.x,dt.colors.y,dt.colors.z),i.setSpikes(dt.spikes.x,dt.spikes.y,dt.spikes.z),i.setAmplitude(dt.amplitude.x,dt.amplitude.y,dt.amplitude.z),i.setTime(dt.time.x,dt.time.y,dt.time.z),i.setRotation(dt.rotation.x,dt.rotation.y,dt.rotation.z),i.setShininess(dt.shininess),i.setLightIntensity(dt.lightIntensity),i.setOpacity(dt.opacity),i.setWireframe(dt.wireframe),i.audioEffects.breathing=dt.breathing;let r=Math.min(1,1.5/Math.max(dt.spikes.x,dt.spikes.y,dt.spikes.z));i.audioEffects.reactivity=vg.reactivity*r,i.audioEffects.spikeDensity=vg.spikeDensity*r}ar==="jarvis"&&Fi.getJarvis()?.setColors(dt),ar==="eleven"&&Fi.getEleven()?.setColors(dt),Tg()}var xg={blob:Dh,jarvis:mg,eleven:gg},ab={blob:i=>[i.colors.x,i.colors.y,i.colors.z],jarvis:i=>[i.primary,i.secondary,i.accent],eleven:i=>i};window.kwami={looks:()=>Object.fromEntries(Object.entries(xg).map(([i,e])=>[i,Object.entries(e).map(([t,n])=>[t,ab[i](n)])])),show(i,e){let t=xg[i]?.[e];return t?(i!==ar&&(Fi.switchRenderer(i==="blob"?"blob-xyz":i),ar=i,ar!=="blob"&&Fi.setState(jn)),dt=t,Eg(),!0):!1},set(i,e){if(Ml=Math.min(1,Math.max(0,Number(e)||0)),i!==jn){jn=i;let t=Fi.getBlob();t?jn==="thinking"&&!t.isThinking?t.startThinking():jn!=="thinking"&&t.isThinking&&t.stopThinking():Fi.setState(jn)}ll(jn==="idle"&&Ml===0?yg:ib)},seen(){_g=performance.now(),Mg.splice(0).forEach(Sg)},gpu(){let i=document.createElement("canvas").getContext("webgl2"),e=i?.getExtension("WEBGL_debug_renderer_info");return i?String(i.getParameter(e?e.UNMASKED_RENDERER_WEBGL:i.RENDERER)):""}};ll(yg);Eg();})();
/*! Bundled license information:

three/build/three.core.js:
three/build/three.module.js:
  (**
   * @license
   * Copyright 2010-2026 Three.js Authors
   * SPDX-License-Identifier: MIT
   *)
*/
